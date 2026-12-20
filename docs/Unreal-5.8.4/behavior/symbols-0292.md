# Записи 291001–292000

[По модулям](README.md) · [Предыдущий том](symbols-0291.md) · [Следующий том](symbols-0293.md)

<a id="sym-291001"></a>

## Api::clear_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1033 · function

```
void Api::clear_syntax()
```

Выполняет присваивание syntax_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1033–1035

```
1034 Записывает в syntax_ значение 0
```

<a id="sym-291002"></a>

## Api::_internal_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1036 · function

```
::PROTOBUF_NAMESPACE_ID::Syntax Api::_internal_syntax() const
```

AST · строки 1036–1038

```
1037 Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::Syntax >(syntax_)
```

<a id="sym-291003"></a>

## Api::syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1039 · function

```
::PROTOBUF_NAMESPACE_ID::Syntax Api::syntax() const
```

Возвращает результат _internal_syntax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1042

```
1041 Возвращает _internal_syntax()
```

<a id="sym-291004"></a>

## Api::_internal_set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1043 · function

```
void Api::_internal_set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

Выполняет присваивание syntax_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1043–1046

```
1045 Записывает в syntax_ значение value
```

<a id="sym-291005"></a>

## Api::set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1047 · function

```
void Api::set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

Передаёт управление _internal_set_syntax с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1047–1050

```
1048 Вызывает _internal_set_syntax(value)
```

<a id="sym-291006"></a>

## Method::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1057 · function

```
void Method::clear_name()
```

Передаёт управление name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1057–1059

```
1058 Вызывает name_.ClearToEmpty()
```

<a id="sym-291007"></a>

## Method::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1060 · function

```
const std::string & Method::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1060–1063

```
1062 Возвращает _internal_name()
```

<a id="sym-291008"></a>

## Method::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1066 · function

```
PROTOBUF_ALWAYS_INLINE void Method::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 1066–1070

```
1068 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-291009"></a>

## Method::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1071 · function

```
std::string * Method::mutable_name()
```

AST · строки 1071–1075

```
1072 Объявляет — std::string* _s = _internal_mutable_name();
1074 Возвращает _s
```

<a id="sym-291010"></a>

## Method::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1076 · function

```
const std::string & Method::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1076–1078

```
1077 Возвращает name_.Get()
```

<a id="sym-291011"></a>

## Method::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1079 · function

```
void Method::_internal_set_name(const std::string & value)
```

AST · строки 1079–1082

```
1081 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-291012"></a>

## Method::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1083 · function

```
std::string * Method::_internal_mutable_name()
```

AST · строки 1083–1086

```
1085 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-291013"></a>

## Method::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1087 · function

```
std::string * Method::release_name()
```

Возвращает результат name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1090

```
1089 Возвращает name_.Release()
```

<a id="sym-291014"></a>

## Method::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1091 · function

```
void Method::set_allocated_name(std::string * name)
```

AST · строки 1091–1104

```
1092 Если (name != nullptr)
1094 Иначе
1097 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
1098 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1099   Если (name_.IsDefault())
1100     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-291015"></a>

## Method::clear_request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1107 · function

```
void Method::clear_request_type_url()
```

Передаёт управление request_type_url_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1107–1109

```
1108 Вызывает request_type_url_.ClearToEmpty()
```

<a id="sym-291016"></a>

## Method::request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1110 · function

```
const std::string & Method::request_type_url() const
```

Возвращает результат _internal_request_type_url без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1110–1113

```
1112 Возвращает _internal_request_type_url()
```

<a id="sym-291017"></a>

## Method::set_request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1116 · function

```
PROTOBUF_ALWAYS_INLINE void Method::set_request_type_url(ArgT0 && arg0,ArgT...args)
```

AST · строки 1116–1120

```
1118 Вызывает request_type_url_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-291018"></a>

## Method::mutable_request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1121 · function

```
std::string * Method::mutable_request_type_url()
```

AST · строки 1121–1125

```
1122 Объявляет — std::string* _s = _internal_mutable_request_type_url();
1124 Возвращает _s
```

<a id="sym-291019"></a>

## Method::_internal_request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1126 · function

```
const std::string & Method::_internal_request_type_url() const
```

Возвращает результат request_type_url_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1126–1128

```
1127 Возвращает request_type_url_.Get()
```

<a id="sym-291020"></a>

## Method::_internal_set_request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1129 · function

```
void Method::_internal_set_request_type_url(const std::string & value)
```

AST · строки 1129–1132

```
1131 Вызывает request_type_url_.Set(value, GetArenaForAllocation())
```

<a id="sym-291021"></a>

## Method::_internal_mutable_request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1133 · function

```
std::string * Method::_internal_mutable_request_type_url()
```

AST · строки 1133–1136

```
1135 Возвращает request_type_url_.Mutable(GetArenaForAllocation())
```

<a id="sym-291022"></a>

## Method::release_request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1137 · function

```
std::string * Method::release_request_type_url()
```

Возвращает результат request_type_url_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1137–1140

```
1139 Возвращает request_type_url_.Release()
```

<a id="sym-291023"></a>

## Method::set_allocated_request_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1141 · function

```
void Method::set_allocated_request_type_url(std::string * request_type_url)
```

AST · строки 1141–1154

```
1142 Если (request_type_url != nullptr)
1144 Иначе
1147 Вызывает request_type_url_.SetAllocated(request_type_url, GetArenaForAllocation())
1148 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1149   Если (request_type_url_.IsDefault())
1150     Вызывает request_type_url_.Set("", GetArenaForAllocation())
```

<a id="sym-291024"></a>

## Method::clear_request_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1157 · function

```
void Method::clear_request_streaming()
```

Выполняет присваивание request_streaming_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1157–1159

```
1158 Записывает в request_streaming_ значение false
```

<a id="sym-291025"></a>

## Method::_internal_request_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1160 · function

```
bool Method::_internal_request_streaming() const
```

AST · строки 1160–1162

```
1161 Возвращает request_streaming_
```

<a id="sym-291026"></a>

## Method::request_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1163 · function

```
bool Method::request_streaming() const
```

Возвращает результат _internal_request_streaming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1166

```
1165 Возвращает _internal_request_streaming()
```

<a id="sym-291027"></a>

## Method::_internal_set_request_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1167 · function

```
void Method::_internal_set_request_streaming(bool value)
```

Выполняет присваивание request_streaming_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1167–1170

```
1169 Записывает в request_streaming_ значение value
```

<a id="sym-291028"></a>

## Method::set_request_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1171 · function

```
void Method::set_request_streaming(bool value)
```

Передаёт управление _internal_set_request_streaming с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1172 Вызывает _internal_set_request_streaming(value)
```

<a id="sym-291029"></a>

## Method::clear_response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1177 · function

```
void Method::clear_response_type_url()
```

Передаёт управление response_type_url_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1179

```
1178 Вызывает response_type_url_.ClearToEmpty()
```

<a id="sym-291030"></a>

## Method::response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1180 · function

```
const std::string & Method::response_type_url() const
```

Возвращает результат _internal_response_type_url без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1180–1183

```
1182 Возвращает _internal_response_type_url()
```

<a id="sym-291031"></a>

## Method::set_response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1186 · function

```
PROTOBUF_ALWAYS_INLINE void Method::set_response_type_url(ArgT0 && arg0,ArgT...args)
```

AST · строки 1186–1190

```
1188 Вызывает response_type_url_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-291032"></a>

## Method::mutable_response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1191 · function

```
std::string * Method::mutable_response_type_url()
```

AST · строки 1191–1195

```
1192 Объявляет — std::string* _s = _internal_mutable_response_type_url();
1194 Возвращает _s
```

<a id="sym-291033"></a>

## Method::_internal_response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1196 · function

```
const std::string & Method::_internal_response_type_url() const
```

Возвращает результат response_type_url_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1196–1198

```
1197 Возвращает response_type_url_.Get()
```

<a id="sym-291034"></a>

## Method::_internal_set_response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1199 · function

```
void Method::_internal_set_response_type_url(const std::string & value)
```

AST · строки 1199–1202

```
1201 Вызывает response_type_url_.Set(value, GetArenaForAllocation())
```

<a id="sym-291035"></a>

## Method::_internal_mutable_response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1203 · function

```
std::string * Method::_internal_mutable_response_type_url()
```

AST · строки 1203–1206

```
1205 Возвращает response_type_url_.Mutable(GetArenaForAllocation())
```

<a id="sym-291036"></a>

## Method::release_response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1207 · function

```
std::string * Method::release_response_type_url()
```

Возвращает результат response_type_url_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1207–1210

```
1209 Возвращает response_type_url_.Release()
```

<a id="sym-291037"></a>

## Method::set_allocated_response_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1211 · function

```
void Method::set_allocated_response_type_url(std::string * response_type_url)
```

AST · строки 1211–1224

```
1212 Если (response_type_url != nullptr)
1214 Иначе
1217 Вызывает response_type_url_.SetAllocated(response_type_url, GetArenaForAllocation())
1218 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1219   Если (response_type_url_.IsDefault())
1220     Вызывает response_type_url_.Set("", GetArenaForAllocation())
```

<a id="sym-291038"></a>

## Method::clear_response_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1227 · function

```
void Method::clear_response_streaming()
```

Выполняет присваивание response_streaming_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1227–1229

```
1228 Записывает в response_streaming_ значение false
```

<a id="sym-291039"></a>

## Method::_internal_response_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1230 · function

```
bool Method::_internal_response_streaming() const
```

AST · строки 1230–1232

```
1231 Возвращает response_streaming_
```

<a id="sym-291040"></a>

## Method::response_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1233 · function

```
bool Method::response_streaming() const
```

Возвращает результат _internal_response_streaming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1233–1236

```
1235 Возвращает _internal_response_streaming()
```

<a id="sym-291041"></a>

## Method::_internal_set_response_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1237 · function

```
void Method::_internal_set_response_streaming(bool value)
```

Выполняет присваивание response_streaming_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1237–1240

```
1239 Записывает в response_streaming_ значение value
```

<a id="sym-291042"></a>

## Method::set_response_streaming

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1241 · function

```
void Method::set_response_streaming(bool value)
```

Передаёт управление _internal_set_response_streaming с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1241–1244

```
1242 Вызывает _internal_set_response_streaming(value)
```

<a id="sym-291043"></a>

## Method::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1247 · function

```
int Method::_internal_options_size() const
```

Возвращает результат options_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1249

```
1248 Возвращает options_.size()
```

<a id="sym-291044"></a>

## Method::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1250 · function

```
int Method::options_size() const
```

Возвращает результат _internal_options_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1250–1252

```
1251 Возвращает _internal_options_size()
```

<a id="sym-291045"></a>

## Method::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1253 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Method::mutable_options(int index)
```

Возвращает результат options_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1253–1256

```
1255 Возвращает options_.Mutable(index)
```

<a id="sym-291046"></a>

## Method::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1258 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * Method::mutable_options()
```

Применяет унарный оператор & к options_ и возвращает результат.

AST · строки 1258–1261

```
1260 Возвращает &options_
```

<a id="sym-291047"></a>

## Method::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1262 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & Method::_internal_options(int index) const
```

Возвращает результат options_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1262–1264

```
1263 Возвращает options_.Get(index)
```

<a id="sym-291048"></a>

## Method::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1265 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & Method::options(int index) const
```

Возвращает результат _internal_options с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1265–1268

```
1267 Возвращает _internal_options(index)
```

<a id="sym-291049"></a>

## Method::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1269 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Method::_internal_add_options()
```

Возвращает результат options_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1269–1271

```
1270 Возвращает options_.Add()
```

<a id="sym-291050"></a>

## Method::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1272 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Method::add_options()
```

AST · строки 1272–1276

```
1273 Объявляет — ::PROTOBUF_NAMESPACE_ID::Option* _add = _internal_add_options();
1275 Возвращает _add
```

<a id="sym-291051"></a>

## Method::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1278 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & Method::options() const
```

AST · строки 1278–1281

```
1280 Возвращает options_
```

<a id="sym-291052"></a>

## Method::clear_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1284 · function

```
void Method::clear_syntax()
```

Выполняет присваивание syntax_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1284–1286

```
1285 Записывает в syntax_ значение 0
```

<a id="sym-291053"></a>

## Method::_internal_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1287 · function

```
::PROTOBUF_NAMESPACE_ID::Syntax Method::_internal_syntax() const
```

AST · строки 1287–1289

```
1288 Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::Syntax >(syntax_)
```

<a id="sym-291054"></a>

## Method::syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1290 · function

```
::PROTOBUF_NAMESPACE_ID::Syntax Method::syntax() const
```

Возвращает результат _internal_syntax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1290–1293

```
1292 Возвращает _internal_syntax()
```

<a id="sym-291055"></a>

## Method::_internal_set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1294 · function

```
void Method::_internal_set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

Выполняет присваивание syntax_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1294–1297

```
1296 Записывает в syntax_ значение value
```

<a id="sym-291056"></a>

## Method::set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1298 · function

```
void Method::set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

Передаёт управление _internal_set_syntax с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1298–1301

```
1299 Вызывает _internal_set_syntax(value)
```

<a id="sym-291057"></a>

## Mixin::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1308 · function

```
void Mixin::clear_name()
```

Передаёт управление name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1308–1310

```
1309 Вызывает name_.ClearToEmpty()
```

<a id="sym-291058"></a>

## Mixin::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1311 · function

```
const std::string & Mixin::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1311–1314

```
1313 Возвращает _internal_name()
```

<a id="sym-291059"></a>

## Mixin::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1317 · function

```
PROTOBUF_ALWAYS_INLINE void Mixin::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 1317–1321

```
1319 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-291060"></a>

## Mixin::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1322 · function

```
std::string * Mixin::mutable_name()
```

AST · строки 1322–1326

```
1323 Объявляет — std::string* _s = _internal_mutable_name();
1325 Возвращает _s
```

<a id="sym-291061"></a>

## Mixin::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1327 · function

```
const std::string & Mixin::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1327–1329

```
1328 Возвращает name_.Get()
```

<a id="sym-291062"></a>

## Mixin::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1330 · function

```
void Mixin::_internal_set_name(const std::string & value)
```

AST · строки 1330–1333

```
1332 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-291063"></a>

## Mixin::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1334 · function

```
std::string * Mixin::_internal_mutable_name()
```

AST · строки 1334–1337

```
1336 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-291064"></a>

## Mixin::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1338 · function

```
std::string * Mixin::release_name()
```

Возвращает результат name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1338–1341

```
1340 Возвращает name_.Release()
```

<a id="sym-291065"></a>

## Mixin::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1342 · function

```
void Mixin::set_allocated_name(std::string * name)
```

AST · строки 1342–1355

```
1343 Если (name != nullptr)
1345 Иначе
1348 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
1349 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1350   Если (name_.IsDefault())
1351     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-291066"></a>

## Mixin::clear_root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1358 · function

```
void Mixin::clear_root()
```

Передаёт управление root_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1358–1360

```
1359 Вызывает root_.ClearToEmpty()
```

<a id="sym-291067"></a>

## Mixin::root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1361 · function

```
const std::string & Mixin::root() const
```

Возвращает результат _internal_root без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1361–1364

```
1363 Возвращает _internal_root()
```

<a id="sym-291068"></a>

## Mixin::set_root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1367 · function

```
PROTOBUF_ALWAYS_INLINE void Mixin::set_root(ArgT0 && arg0,ArgT...args)
```

AST · строки 1367–1371

```
1369 Вызывает root_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-291069"></a>

## Mixin::mutable_root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1372 · function

```
std::string * Mixin::mutable_root()
```

AST · строки 1372–1376

```
1373 Объявляет — std::string* _s = _internal_mutable_root();
1375 Возвращает _s
```

<a id="sym-291070"></a>

## Mixin::_internal_root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1377 · function

```
const std::string & Mixin::_internal_root() const
```

Возвращает результат root_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1377–1379

```
1378 Возвращает root_.Get()
```

<a id="sym-291071"></a>

## Mixin::_internal_set_root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1380 · function

```
void Mixin::_internal_set_root(const std::string & value)
```

AST · строки 1380–1383

```
1382 Вызывает root_.Set(value, GetArenaForAllocation())
```

<a id="sym-291072"></a>

## Mixin::_internal_mutable_root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1384 · function

```
std::string * Mixin::_internal_mutable_root()
```

AST · строки 1384–1387

```
1386 Возвращает root_.Mutable(GetArenaForAllocation())
```

<a id="sym-291073"></a>

## Mixin::release_root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1388 · function

```
std::string * Mixin::release_root()
```

Возвращает результат root_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1388–1391

```
1390 Возвращает root_.Release()
```

<a id="sym-291074"></a>

## Mixin::set_allocated_root

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/api.pb.h, строка 1392 · function

```
void Mixin::set_allocated_root(std::string * root)
```

AST · строки 1392–1405

```
1393 Если (root != nullptr)
1395 Иначе
1398 Вызывает root_.SetAllocated(root, GetArenaForAllocation())
1399 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1400   Если (root_.IsDefault())
1401     Вызывает root_.Set("", GetArenaForAllocation())
```

<a id="sym-291075"></a>

## google::protobuf::arena_metrics::EnableArenaMetrics

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 74 · prototype

```
void google::protobuf::arena_metrics::EnableArenaMetrics(ArenaOptions * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291076"></a>

## google::protobuf::internal::AlignTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 94 · function

```
PROTOBUF_ALWAYS_INLINE void * google::protobuf::internal::AlignTo(void * ptr,size_t align)
```

AST · строки 94–97

```
95 Возвращает reinterpret_cast<void*>( (reinterpret_cast<uintptr_t>(ptr) + align - 1) & (~align + 1))
```

<a id="sym-291077"></a>

## google::protobuf::internal::arena_destruct_object

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 101 · function

```
void google::protobuf::internal::arena_destruct_object(void * object)
```

AST · строки 101–103

```
102 Вызывает reinterpret_cast<T*>(object)->~T()
```

<a id="sym-291078"></a>

## google::protobuf::internal::arena_delete_object

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 116 · function

```
void google::protobuf::internal::arena_delete_object(void * object)
```

AST · строки 116–118

```
117 Операция — delete reinterpret_cast<T*>(object)
```

<a id="sym-291079"></a>

## google::protobuf::ArenaOptions::ArenaOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 154 · function

```
google::protobuf::ArenaOptions::ArenaOptions()
```

AST · строки 154–161

```
155 Инициализирует — : start_block_size(internal::AllocationPolicy::kDefaultStartBlockSize), max_block_size(internal::AllocationPolicy::kDefaultMaxBlockSize), initial_block(NULL), initial_block_size(0), block_alloc(nullptr), block_dealloc(nullptr), make_metrics_collector(nullptr)
161 Пустое тело функции.
```

<a id="sym-291080"></a>

## google::protobuf::ArenaOptions::MetricsCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 169 · function

```
internal::ArenaMetricsCollector * google::protobuf::ArenaOptions::MetricsCollector() const
```

AST · строки 169–171

```
170 Возвращает make_metrics_collector ? (*make_metrics_collector)() : nullptr
```

<a id="sym-291081"></a>

## google::protobuf::ArenaOptions::AllocationPolicy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 173 · function

```
internal::AllocationPolicy google::protobuf::ArenaOptions::AllocationPolicy() const
```

AST · строки 173–181

```
174 Объявляет — internal::AllocationPolicy res;
175 Записывает в res.start_block_size значение start_block_size
176 Записывает в res.max_block_size значение max_block_size
177 Записывает в res.block_alloc значение block_alloc
178 Записывает в res.block_dealloc значение block_dealloc
179 Записывает в res.metrics_collector значение MetricsCollector()
180 Возвращает res
```

<a id="sym-291082"></a>

## google::protobuf::Arena::Arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 246 · function

```
google::protobuf::Arena::Arena()
```

AST · строки 246–246

```
246 Инициализирует — : impl_()
246 Пустое тело функции.
```

<a id="sym-291083"></a>

## google::protobuf::Arena::Arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 252 · function

```
google::protobuf::Arena::Arena(char * initial_block,size_t initial_block_size)
```

AST · строки 252–253

```
253 Инициализирует — : impl_(initial_block, initial_block_size)
253 Пустое тело функции.
```

<a id="sym-291084"></a>

## google::protobuf::Arena::Arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 257 · function

```
google::protobuf::Arena::Arena(const ArenaOptions & options)
```

AST · строки 257–259

```
258 Инициализирует — : impl_(options.initial_block, options.initial_block_size, options.AllocationPolicy())
259 Пустое тело функции.
```

<a id="sym-291085"></a>

## google::protobuf::Arena::~Arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 271 · function

```
google::protobuf::Arena::~Arena()
```

AST · строки 271–271

```
271 Пустое тело функции.
```

<a id="sym-291086"></a>

## google::protobuf::Arena::Init

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 274 · function

```
void google::protobuf::Arena::Init(const ArenaOptions &)
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-291087"></a>

## google::protobuf::Arena::CreateMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 287 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::Arena::CreateMessage(Arena * arena,Args &&...args)
```

AST · строки 287–295

```
288 Операция — static_assert( InternalHelper<T>::is_arena_constructable::value, "CreateMessage can only construct types that are ArenaConstructable");
294 Возвращает Arena::CreateMaybeMessage<T>(arena, static_cast<Args&&>(args)...)
```

<a id="sym-291088"></a>

## google::protobuf::Arena::Create

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 313 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::Create(Arena * arena,Args &&...args)
```

AST · строки 313–316

```
314 Возвращает CreateInternal<T>(arena, std::is_convertible<T*, MessageLite*>(), static_cast<Args&&>(args)...)
```

<a id="sym-291089"></a>

## google::protobuf::Arena::AllocateAligned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 319 · function

```
void * google::protobuf::Arena::AllocateAligned(size_t size,size_t align=8)
```

AST · строки 319–330

```
320 Если (align <= 8)
321   Возвращает AllocateAlignedNoHook(internal::AlignUpTo8(size))
322 Иначе
328   Возвращает internal::AlignTo(AllocateAlignedNoHook(size + align - 8), align)
```

<a id="sym-291090"></a>

## google::protobuf::Arena::CreateArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 339 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::CreateArray(Arena * arena,size_t num_elements)
```

AST · строки 339–352

```
341 Операция — static_assert(std::is_trivial<T>::value, "CreateArray requires a trivially constructible type");
343 Операция — static_assert(std::is_trivially_destructible<T>::value, "CreateArray requires a trivially destructible type");
345 Операция — GOOGLE_CHECK_LE(num_elements, std::numeric_limits<size_t>::max() / sizeof(T)) << "Requested size is too large to fit into size_t."
347 Если (arena == NULL)
348   Возвращает static_cast<T*>(::operator new[](num_elements * sizeof(T)))
349 Иначе
350   Возвращает arena->CreateInternalRawArray<T>(num_elements)
```

<a id="sym-291091"></a>

## google::protobuf::Arena::SpaceAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 360 · function

```
uint64_t google::protobuf::Arena::SpaceAllocated() const
```

Возвращает результат impl_.SpaceAllocated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает impl_.SpaceAllocated()
```

<a id="sym-291092"></a>

## google::protobuf::Arena::SpaceUsed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 365 · function

```
uint64_t google::protobuf::Arena::SpaceUsed() const
```

Возвращает результат impl_.SpaceUsed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–365

```
365 Возвращает impl_.SpaceUsed()
```

<a id="sym-291093"></a>

## google::protobuf::Arena::Reset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 372 · function

```
uint64_t google::protobuf::Arena::Reset()
```

Возвращает результат impl_.Reset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает impl_.Reset()
```

<a id="sym-291094"></a>

## google::protobuf::Arena::Own

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 377 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::Own(T * object)
```

AST · строки 377–379

```
378 Вызывает OwnInternal(object, std::is_convertible<T*, MessageLite*>())
```

<a id="sym-291095"></a>

## google::protobuf::Arena::OwnDestructor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 387 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::OwnDestructor(T * object)
```

AST · строки 387–391

```
388 Если (object != NULL)
389   Вызывает impl_.AddCleanup(object, &internal::arena_destruct_object<T>)
```

<a id="sym-291096"></a>

## google::protobuf::Arena::OwnCustomDestructor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 397 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::OwnCustomDestructor(void * object,void (* destruct)(void *))
```

Передаёт управление impl_.AddCleanup с аргументами object, destruct. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает impl_.AddCleanup(object, destruct)
```

<a id="sym-291097"></a>

## google::protobuf::Arena::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 407 · function

```
PROTOBUF_ALWAYS_INLINE Arena * google::protobuf::Arena::GetArena(const T * value)
```

Возвращает результат GetArenaInternal с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–409

```
408 Возвращает GetArenaInternal(value)
```

<a id="sym-291098"></a>

## google::protobuf::Arena::InternalHelper::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 415 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetOwningArena(const T * p)
```

Возвращает результат p->GetOwningArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–415

```
415 Возвращает p->GetOwningArena()
```

<a id="sym-291099"></a>

## google::protobuf::Arena::InternalHelper::GetArenaForAllocationInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 417 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArenaForAllocationInternal(const T * p,std::true_type)
```

Возвращает результат p->GetArenaForAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает p->GetArenaForAllocation()
```

<a id="sym-291100"></a>

## google::protobuf::Arena::InternalHelper::GetArenaForAllocationInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 422 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArenaForAllocationInternal(const T * p,std::false_type)
```

AST с фрагментами · строки 422–426

```
424 Возвращает GetArenaForAllocationForNonMessage( p, typename is_arena_constructable::type())
```

<a id="sym-291101"></a>

## google::protobuf::Arena::InternalHelper::GetArenaForAllocationForNonMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 428 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArenaForAllocationForNonMessage(const T * p,std::true_type)
```

Возвращает результат p->GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает p->GetArena()
```

<a id="sym-291102"></a>

## google::protobuf::Arena::InternalHelper::GetArenaForAllocationForNonMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 433 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArenaForAllocationForNonMessage(const T * p,std::false_type)
```

AST с фрагментами · строки 433–437

```
435 Возвращает GetArenaForAllocationForNonMessageNonArenaConstructible( p, typename has_get_arena::type())
```

<a id="sym-291103"></a>

## google::protobuf::Arena::InternalHelper::GetArenaForAllocationForNonMessageNonArenaConstructible

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 439 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArenaForAllocationForNonMessageNonArenaConstructible(const T * p,std::true_type)
```

Возвращает результат p->GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает p->GetArena()
```

<a id="sym-291104"></a>

## google::protobuf::Arena::InternalHelper::GetArenaForAllocationForNonMessageNonArenaConstructible

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 444 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArenaForAllocationForNonMessageNonArenaConstructible(const T *,std::false_type)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 444–447

```
446 Возвращает nullptr
```

<a id="sym-291105"></a>

## google::protobuf::Arena::InternalHelper::DestructorSkippable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 450 · prototype

```
char google::protobuf::Arena::InternalHelper::DestructorSkippable(const typename U::DestructorSkippable_ *)
```

Реализация для этой записи пока не установлена.

<a id="sym-291106"></a>

## google::protobuf::Arena::InternalHelper::DestructorSkippable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 452 · prototype

```
double google::protobuf::Arena::InternalHelper::DestructorSkippable(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-291107"></a>

## google::protobuf::Arena::InternalHelper::ArenaConstructable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 461 · prototype

```
char google::protobuf::Arena::InternalHelper::ArenaConstructable(const typename U::InternalArenaConstructable_ *)
```

Реализация для этой записи пока не установлена.

<a id="sym-291108"></a>

## google::protobuf::Arena::InternalHelper::ArenaConstructable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 464 · prototype

```
double google::protobuf::Arena::InternalHelper::ArenaConstructable(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-291109"></a>

## google::protobuf::Arena::InternalHelper::HasGetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 476 · prototype

```
char google::protobuf::Arena::InternalHelper::HasGetArena(decltype(& U::GetArena) )
```

Реализация для этой записи пока не установлена.

<a id="sym-291110"></a>

## google::protobuf::Arena::InternalHelper::HasGetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 478 · prototype

```
double google::protobuf::Arena::InternalHelper::HasGetArena(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-291111"></a>

## google::protobuf::Arena::InternalHelper::Construct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 485 · function

```
T * google::protobuf::Arena::InternalHelper::Construct(void * ptr,Args &&...args)
```

AST · строки 485–487

```
486 Возвращает new (ptr) T(static_cast<Args&&>(args)...)
```

<a id="sym-291112"></a>

## google::protobuf::Arena::InternalHelper::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 489 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::Arena::InternalHelper::New()
```

AST · строки 489–491

```
490 Возвращает new T(nullptr)
```

<a id="sym-291113"></a>

## google::protobuf::Arena::InternalHelper::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 493 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArena(const T * p)
```

Возвращает результат p->GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает p->GetArena()
```

<a id="sym-291114"></a>

## google::protobuf::Arena::InternalGetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 502 · function

```
Arena * google::protobuf::Arena::InternalGetOwningArena(const T * p)
```

AST · строки 502–504

```
503 Возвращает InternalHelper<T>::GetOwningArena(p)
```

<a id="sym-291115"></a>

## google::protobuf::Arena::InternalGetArenaForAllocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 509 · function

```
Arena * google::protobuf::Arena::InternalGetArenaForAllocation(const T * p)
```

AST · строки 509–512

```
510 Возвращает InternalHelper<T>::GetArenaForAllocationInternal( p, std::is_convertible<T*, MessageLite*>())
```

<a id="sym-291116"></a>

## google::protobuf::Arena::InternalCreateMessageOwnedArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 515 · function

```
Arena * google::protobuf::Arena::InternalCreateMessageOwnedArena()
```

AST · строки 515–517

```
516 Возвращает new Arena(internal::MessageOwned{})
```

<a id="sym-291117"></a>

## google::protobuf::Arena::InternalIsMessageOwnedArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 520 · function

```
bool google::protobuf::Arena::InternalIsMessageOwnedArena()
```

Возвращает результат IsMessageOwned без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–520

```
520 Возвращает IsMessageOwned()
```

<a id="sym-291118"></a>

## google::protobuf::Arena::Arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 547 · function

```
google::protobuf::Arena::Arena(internal::MessageOwned)
```

AST · строки 547–547

```
547 Инициализирует — : impl_(internal::MessageOwned{})
547 Пустое тело функции.
```

<a id="sym-291119"></a>

## google::protobuf::Arena::IsMessageOwned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 550 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::Arena::IsMessageOwned() const
```

Возвращает результат impl_.IsMessageOwned без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–552

```
551 Возвращает impl_.IsMessageOwned()
```

<a id="sym-291120"></a>

## google::protobuf::Arena::ReturnArrayMemory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 554 · function

```
void google::protobuf::Arena::ReturnArrayMemory(void * p,size_t size)
```

Передаёт управление impl_.ReturnArrayMemory с аргументами p, size. Сам вызов записан как отдельная инструкция.

AST · строки 554–556

```
555 Вызывает impl_.ReturnArrayMemory(p, size)
```

<a id="sym-291121"></a>

## google::protobuf::Arena::CreateMessageInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 559 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::CreateMessageInternal(Arena * arena,Args &&...args)
```

AST · строки 559–569

```
561 Операция — static_assert( InternalHelper<T>::is_arena_constructable::value, "CreateMessage can only construct types that are ArenaConstructable");
564 Если (arena == NULL)
565   Возвращает new T(nullptr, static_cast<Args&&>(args)...)
566 Иначе
567   Возвращает arena->DoCreateMessage<T>(static_cast<Args&&>(args)...)
```

<a id="sym-291122"></a>

## google::protobuf::Arena::CreateMessageInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 575 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::CreateMessageInternal(Arena * arena)
```

AST · строки 575–586

```
576 Операция — static_assert( InternalHelper<T>::is_arena_constructable::value, "CreateMessage can only construct types that are ArenaConstructable");
579 Если (arena == NULL)
582   Возвращает InternalHelper<T>::New()
583 Иначе
584   Возвращает arena->DoCreateMessage<T>()
```

<a id="sym-291123"></a>

## google::protobuf::Arena::AllocateInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 590 · function

```
PROTOBUF_NDEBUG_INLINE void * google::protobuf::Arena::AllocateInternal(size_t size,size_t align,void (* destructor)(void *),const std::type_info * type)
```

AST · строки 590–610

```
594 Если (destructor == nullptr)
595   Возвращает AllocateAlignedWithHook(size, align, type)
596 Иначе
597   Если (align <= 8)
598     Объявляет — auto res = AllocateAlignedWithCleanup(internal::AlignUpTo8(size), type);
599     Записывает в res.second->elem значение res.first
600     Записывает в res.second->cleanup значение destructor
601     Возвращает res.first
602   Иначе
603     Объявляет — auto res = AllocateAlignedWithCleanup(size + align - 8, type);
604     Объявляет — auto ptr = internal::AlignTo(res.first, align);
605     Записывает в res.second->elem значение ptr
606     Записывает в res.second->cleanup значение destructor
607     Возвращает ptr
```

<a id="sym-291124"></a>

## google::protobuf::Arena::DoCreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 618 · function

```
PROTOBUF_ALWAYS_INLINE Msg * google::protobuf::Arena::DoCreateMaybeMessage(Arena * arena,std::true_type,Args &&...args)
```

AST · строки 618–622

```
621 Возвращает CreateMessageInternal<Msg>(arena, std::forward<Args>(args)...)
```

<a id="sym-291125"></a>

## google::protobuf::Arena::DoCreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 625 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::Arena::DoCreateMaybeMessage(Arena * arena,std::false_type,Args &&...args)
```

AST · строки 625–629

```
628 Возвращает Create<T>(arena, std::forward<Args>(args)...)
```

<a id="sym-291126"></a>

## google::protobuf::Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 632 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::Arena::CreateMaybeMessage(Arena * arena,Args &&...args)
```

AST · строки 632–636

```
634 Возвращает DoCreateMaybeMessage<T>(arena, is_arena_constructable<T>(), std::forward<Args>(args)...)
```

<a id="sym-291127"></a>

## google::protobuf::Arena::CreateInternalRawArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 641 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::CreateInternalRawArray(size_t num_elements)
```

AST · строки 641–649

```
642 Операция — GOOGLE_CHECK_LE(num_elements, std::numeric_limits<size_t>::max() / sizeof(T)) << "Requested size is too large to fit into size_t."
646 Объявляет — const size_t n = sizeof(T) * num_elements;
647 Возвращает static_cast<T*>( AllocateAlignedWithHookForArray(n, alignof(T), RTTI_TYPE_ID(T)))
```

<a id="sym-291128"></a>

## google::protobuf::Arena::DoCreateMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 652 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::DoCreateMessage(Args &&...args)
```

AST · строки 652–660

```
653 Возвращает InternalHelper<T>::Construct( AllocateInternal(sizeof(T), alignof(T), internal::ObjectDestructor< InternalHelper<T>::is_destructor_skippable::value, T>::destructor, RTTI_TYPE_ID(T)), this, std::forward<Args>(args)...)
```

<a id="sym-291129"></a>

## google::protobuf::Arena::CreateInArenaStorage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 666 · function

```
void google::protobuf::Arena::CreateInArenaStorage(T * ptr,Arena * arena,Args &&...args)
```

AST с фрагментами · строки 666–675

```
667 Фрагмент с неоднозначным синтаксисом — CreateInArenaStorageInternal(ptr, arena, typename is_arena_constructable<T>::type(), std::forward<Args>(args)...)
669 Операция — ;
670 Если (arena != nullptr)
671   Фрагмент с неоднозначным синтаксисом — RegisterDestructorInternal( ptr, arena, typename InternalHelper<T>::is_destructor_skippable::type())
673   Операция — ;
```

<a id="sym-291130"></a>

## google::protobuf::Arena::CreateInArenaStorageInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 678 · function

```
void google::protobuf::Arena::CreateInArenaStorageInternal(T * ptr,Arena * arena,std::true_type,Args &&...args)
```

AST · строки 678–681

```
680 Вызывает InternalHelper<T>::Construct(ptr, arena, std::forward<Args>(args)...)
```

<a id="sym-291131"></a>

## google::protobuf::Arena::CreateInArenaStorageInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 683 · function

```
void google::protobuf::Arena::CreateInArenaStorageInternal(T * ptr,Arena *,std::false_type,Args &&...args)
```

AST · строки 683–686

```
685 Операция — new (ptr) T(std::forward<Args>(args)...)
```

<a id="sym-291132"></a>

## google::protobuf::Arena::RegisterDestructorInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 689 · function

```
void google::protobuf::Arena::RegisterDestructorInternal(T *,Arena *,std::true_type)
```

AST · строки 689–690

```
690 Пустое тело функции.
```

<a id="sym-291133"></a>

## google::protobuf::Arena::RegisterDestructorInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 692 · function

```
void google::protobuf::Arena::RegisterDestructorInternal(T * ptr,Arena * arena,std::false_type)
```

Передаёт управление arena->OwnDestructor с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает arena->OwnDestructor(ptr)
```

<a id="sym-291134"></a>

## google::protobuf::Arena::CreateInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 700 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::Arena::CreateInternal(Arena * arena,std::true_type,Args &&...args)
```

AST · строки 700–714

```
702 Если (arena == nullptr)
703   Возвращает new T(std::forward<Args>(args)...)
704 Иначе
705   Объявляет — auto destructor = internal::ObjectDestructor<std::is_trivially_destructible<T>::value, T>::destructor;
708   Объявляет — T* result = new (arena->AllocateInternal(sizeof(T), alignof(T), destructor, RTTI_TYPE_ID(T))) T(std::forward<Args>(args)...);
712   Возвращает result
```

<a id="sym-291135"></a>

## google::protobuf::Arena::CreateInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 716 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::Arena::CreateInternal(Arena * arena,std::false_type,Args &&...args)
```

AST · строки 716–728

```
718 Если (arena == nullptr)
719   Возвращает new T(std::forward<Args>(args)...)
720 Иначе
721   Объявляет — auto destructor = internal::ObjectDestructor<std::is_trivially_destructible<T>::value, T>::destructor;
724   Возвращает new (arena->AllocateInternal(sizeof(T), alignof(T), destructor, RTTI_TYPE_ID(T))) T(std::forward<Args>(args)...)
```

<a id="sym-291136"></a>

## google::protobuf::Arena::OwnInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 736 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::OwnInternal(T * object,std::true_type)
```

AST · строки 736–740

```
737 Если (object != NULL)
738   Вызывает impl_.AddCleanup(object, &internal::arena_delete_object<MessageLite>)
```

<a id="sym-291137"></a>

## google::protobuf::Arena::OwnInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 742 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::OwnInternal(T * object,std::false_type)
```

AST · строки 742–746

```
743 Если (object != NULL)
744   Вызывает impl_.AddCleanup(object, &internal::arena_delete_object<T>)
```

<a id="sym-291138"></a>

## google::protobuf::Arena::GetArenaInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 753 · function

```
PROTOBUF_ALWAYS_INLINE Arena * google::protobuf::Arena::GetArenaInternal(const T * value)
```

AST · строки 753–755

```
754 Возвращает InternalHelper<T>::GetArena(value)
```

<a id="sym-291139"></a>

## google::protobuf::Arena::GetArenaInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 760 · function

```
PROTOBUF_ALWAYS_INLINE Arena * google::protobuf::Arena::GetArenaInternal(const T * value)
```

Возвращает результат value->GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–762

```
761 Возвращает value->GetArena()
```

<a id="sym-291140"></a>

## google::protobuf::Arena::GetArenaInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 767 · function

```
PROTOBUF_ALWAYS_INLINE Arena * google::protobuf::Arena::GetArenaInternal(const T * value)
```

AST · строки 767–770

```
768 Операция — (void)value
769 Возвращает nullptr
```

<a id="sym-291141"></a>

## google::protobuf::Arena::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 773 · function

```
PROTOBUF_ALWAYS_INLINE Arena * google::protobuf::Arena::GetOwningArena(const T * value)
```

AST · строки 773–776

```
774 Возвращает GetOwningArenaInternal( value, std::is_convertible<T*, MessageLite*>())
```

<a id="sym-291142"></a>

## google::protobuf::Arena::GetOwningArenaInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 781 · function

```
PROTOBUF_ALWAYS_INLINE Arena * google::protobuf::Arena::GetOwningArenaInternal(const T * value,std::true_type)
```

AST · строки 781–784

```
783 Возвращает InternalHelper<T>::GetOwningArena(value)
```

<a id="sym-291143"></a>

## google::protobuf::Arena::GetOwningArenaInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 786 · function

```
PROTOBUF_ALWAYS_INLINE Arena * google::protobuf::Arena::GetOwningArenaInternal(const T *,std::false_type)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 786–789

```
788 Возвращает nullptr
```

<a id="sym-291144"></a>

## google::protobuf::Arena::AllocateAlignedWithHookForArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 791 · function

```
void * google::protobuf::Arena::AllocateAlignedWithHookForArray(size_t n,size_t align,const std::type_info * type)
```

AST · строки 791–804

```
793 Если (align <= 8)
794   Возвращает AllocateAlignedWithHookForArray(internal::AlignUpTo8(n), type)
795 Иначе
801   Возвращает internal::AlignTo( AllocateAlignedWithHookForArray(n + align - 8, type), align)
```

<a id="sym-291145"></a>

## google::protobuf::Arena::AllocateAlignedWithHook

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 806 · function

```
void * google::protobuf::Arena::AllocateAlignedWithHook(size_t n,size_t align,const std::type_info * type)
```

AST · строки 806–819

```
808 Если (align <= 8)
809   Возвращает AllocateAlignedWithHook(internal::AlignUpTo8(n), type)
810 Иначе
816   Возвращает internal::AlignTo(AllocateAlignedWithHook(n + align - 8, type), align)
```

<a id="sym-291146"></a>

## google::protobuf::Arena::AllocateAlignedNoHook

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 821 · prototype

```
void * google::protobuf::Arena::AllocateAlignedNoHook(size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 321](symbols-0292.md#sym-291089)

<a id="sym-291147"></a>

## google::protobuf::Arena::AllocateAlignedWithHook

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 822 · prototype

```
void * google::protobuf::Arena::AllocateAlignedWithHook(size_t n,const std::type_info * type)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 595](symbols-0292.md#sym-291123)

<a id="sym-291148"></a>

## google::protobuf::Arena::AllocateAlignedWithHookForArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 823 · prototype

```
void * google::protobuf::Arena::AllocateAlignedWithHookForArray(size_t n,const std::type_info * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-291149"></a>

## google::protobuf::Arena::AllocateAlignedWithCleanup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena.h, строка 825 · prototype

```
std::pair<void *,internal::SerialArena::CleanupNode * > google::protobuf::Arena::AllocateAlignedWithCleanup(size_t n,const std::type_info * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-291150"></a>

## google::protobuf::internal::AlignUpTo8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 58 · function

```
size_t google::protobuf::internal::AlignUpTo8(size_t n)
```

AST · строки 58–61

```
60 Возвращает (n + 7) & static_cast<size_t>(-8)
```

<a id="sym-291151"></a>

## google::protobuf::internal::ArenaMetricsCollector::ArenaMetricsCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 68 · function

```
google::protobuf::internal::ArenaMetricsCollector::ArenaMetricsCollector(bool record_allocs)
```

AST · строки 68–68

```
68 Инициализирует — : record_allocs_(record_allocs)
68 Пустое тело функции.
```

<a id="sym-291152"></a>

## google::protobuf::internal::ArenaMetricsCollector::OnDestroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 73 · prototype

```
void google::protobuf::internal::ArenaMetricsCollector::OnDestroy(uint64_t space_allocated)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-291153"></a>

## google::protobuf::internal::ArenaMetricsCollector::OnReset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 77 · prototype

```
void google::protobuf::internal::ArenaMetricsCollector::OnReset(uint64_t space_allocated)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-291154"></a>

## google::protobuf::internal::ArenaMetricsCollector::OnAlloc

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 85 · prototype

```
void google::protobuf::internal::ArenaMetricsCollector::OnAlloc(const std::type_info * allocated_type,uint64_t alloc_size)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-291155"></a>

## google::protobuf::internal::ArenaMetricsCollector::RecordAllocs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 90 · function

```
bool google::protobuf::internal::ArenaMetricsCollector::RecordAllocs()
```

AST · строки 90–90

```
90 Возвращает record_allocs_
```

<a id="sym-291156"></a>

## google::protobuf::internal::ArenaMetricsCollector::~ArenaMetricsCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 94 · prototype

```
google::protobuf::internal::ArenaMetricsCollector::~ArenaMetricsCollector()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-291157"></a>

## google::protobuf::internal::AllocationPolicy::IsDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 108 · function

```
bool google::protobuf::internal::AllocationPolicy::IsDefault() const
```

AST · строки 108–112

```
109 Возвращает start_block_size == kDefaultMaxBlockSize && max_block_size == kDefaultMaxBlockSize && block_alloc == nullptr && block_dealloc == nullptr && metrics_collector == nullptr
```

<a id="sym-291158"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::TaggedAllocationPolicyPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 118 · function

```
google::protobuf::internal::TaggedAllocationPolicyPtr::TaggedAllocationPolicyPtr()
```

AST · строки 118–118

```
118 Инициализирует — : policy_(0)
118 Пустое тело функции.
```

<a id="sym-291159"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::TaggedAllocationPolicyPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 120 · function

```
google::protobuf::internal::TaggedAllocationPolicyPtr::TaggedAllocationPolicyPtr(AllocationPolicy * policy)
```

AST · строки 120–121

```
121 Инициализирует — : policy_(reinterpret_cast<uintptr_t>(policy))
121 Пустое тело функции.
```

<a id="sym-291160"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::set_policy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 123 · function

```
void google::protobuf::internal::TaggedAllocationPolicyPtr::set_policy(AllocationPolicy * policy)
```

AST · строки 123–126

```
124 Объявляет — auto bits = policy_ & kTagsMask;
125 Записывает в policy_ значение reinterpret_cast<uintptr_t>(policy) | bits
```

<a id="sym-291161"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 128 · function

```
AllocationPolicy * google::protobuf::internal::TaggedAllocationPolicyPtr::get()
```

AST · строки 128–130

```
129 Возвращает reinterpret_cast<AllocationPolicy*>(policy_ & kPtrMask)
```

<a id="sym-291162"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 131 · function

```
const AllocationPolicy * google::protobuf::internal::TaggedAllocationPolicyPtr::get() const
```

AST · строки 131–133

```
132 Возвращает reinterpret_cast<const AllocationPolicy*>(policy_ & kPtrMask)
```

<a id="sym-291163"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 135 · function

```
AllocationPolicy & google::protobuf::internal::TaggedAllocationPolicyPtr::operator *()
```

Границы Ctags · строки 135–135

```
135 Возвращает *get()
```

<a id="sym-291164"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 136 · function

```
const AllocationPolicy & google::protobuf::internal::TaggedAllocationPolicyPtr::operator *() const
```

Границы Ctags · строки 136–136

```
136 Возвращает *get()
```

<a id="sym-291165"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 138 · function

```
AllocationPolicy * google::protobuf::internal::TaggedAllocationPolicyPtr::operator ->()
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает get()
```

<a id="sym-291166"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 139 · function

```
const AllocationPolicy * google::protobuf::internal::TaggedAllocationPolicyPtr::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает get()
```

<a id="sym-291167"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::is_user_owned_initial_block

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 141 · function

```
bool google::protobuf::internal::TaggedAllocationPolicyPtr::is_user_owned_initial_block() const
```

AST · строки 141–143

```
142 Возвращает static_cast<bool>(get_mask<kUserOwnedInitialBlock>())
```

<a id="sym-291168"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::set_is_user_owned_initial_block

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 144 · function

```
void google::protobuf::internal::TaggedAllocationPolicyPtr::set_is_user_owned_initial_block(bool v)
```

AST · строки 144–146

```
145 Вызывает set_mask<kUserOwnedInitialBlock>(v)
```

<a id="sym-291169"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::should_record_allocs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 148 · function

```
bool google::protobuf::internal::TaggedAllocationPolicyPtr::should_record_allocs() const
```

AST · строки 148–150

```
149 Возвращает static_cast<bool>(get_mask<kRecordAllocs>())
```

<a id="sym-291170"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::set_should_record_allocs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 151 · function

```
void google::protobuf::internal::TaggedAllocationPolicyPtr::set_should_record_allocs(bool v)
```

AST · строки 151–151

```
151 Вызывает set_mask<kRecordAllocs>(v)
```

<a id="sym-291171"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::get_raw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 153 · function

```
uintptr_t google::protobuf::internal::TaggedAllocationPolicyPtr::get_raw() const
```

AST · строки 153–153

```
153 Возвращает policy_
```

<a id="sym-291172"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::RecordAlloc

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 155 · function

```
void google::protobuf::internal::TaggedAllocationPolicyPtr::RecordAlloc(const std::type_info * allocated_type,size_t n) const
```

AST · строки 155–158

```
157 Вызывает get()->metrics_collector->OnAlloc(allocated_type, n)
```

<a id="sym-291173"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::get_mask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 170 · function

```
uintptr_t google::protobuf::internal::TaggedAllocationPolicyPtr::get_mask() const
```

AST · строки 170–172

```
171 Возвращает policy_ & kMask
```

<a id="sym-291174"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::set_mask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 174 · function

```
void google::protobuf::internal::TaggedAllocationPolicyPtr::set_mask(bool v)
```

AST · строки 174–180

```
175 Если (v)
176   Обновляет policy_ операцией |= с kMask
177 Иначе
178   Обновляет policy_ операцией &= с ~kMask
```

<a id="sym-291175"></a>

## google::protobuf::internal::SerialArena::CleanupList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 211 · prototype

```
void google::protobuf::internal::SerialArena::CleanupList()
```

Реализация для этой записи пока не установлена.

<a id="sym-291176"></a>

## google::protobuf::internal::SerialArena::SpaceAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 212 · function

```
uint64_t google::protobuf::internal::SerialArena::SpaceAllocated() const
```

Возвращает результат space_allocated_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–214

```
213 Возвращает space_allocated_.load(std::memory_order_relaxed)
```

<a id="sym-291177"></a>

## google::protobuf::internal::SerialArena::SpaceUsed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 215 · prototype

```
uint64_t google::protobuf::internal::SerialArena::SpaceUsed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291178"></a>

## google::protobuf::internal::SerialArena::HasSpace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 217 · function

```
bool google::protobuf::internal::SerialArena::HasSpace(size_t n) const
```

AST · строки 217–219

```
218 Возвращает n <= static_cast<size_t>(limit_ - ptr_)
```

<a id="sym-291179"></a>

## google::protobuf::internal::SerialArena::TryAllocateFromCachedBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 222 · function

```
PROTOBUF_ALWAYS_INLINE void * google::protobuf::internal::SerialArena::TryAllocateFromCachedBlock(size_t size)
```

AST · строки 222–238

```
223 Если (PROTOBUF_PREDICT_FALSE(size < 16))
223   Возвращает nullptr
226 Объявляет — const size_t index = Bits::Log2FloorNonZero64(size - 1) - 3;
228 Если (index >= cached_block_length_)
228   Возвращает nullptr
229 Объявляет — auto& cached_head = cached_blocks_[index];
230 Если (cached_head == nullptr)
230   Возвращает nullptr
232 Объявляет — void* ret = cached_head;
233 Ветка препроцессора — #ifdef ADDRESS_SANITIZER
234   Вызывает ASAN_UNPOISON_MEMORY_REGION(ret, size)
236 Записывает в cached_head значение cached_head->next
237 Возвращает ret
```

<a id="sym-291180"></a>

## google::protobuf::internal::SerialArena::AllocateAligned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 248 · function

```
void * google::protobuf::internal::SerialArena::AllocateAligned(size_t n,const AllocationPolicy * policy)
```

AST · строки 248–262

```
249 Вызывает GOOGLE_DCHECK_EQ(internal::AlignUpTo8(n), n)
250 Вызывает GOOGLE_DCHECK_GE(limit_, ptr_)
252 Если (alloc_client == AllocationClient::kArray)
253   Если (void* res = TryAllocateFromCachedBlock(n))
254     Возвращает res
258 Если (PROTOBUF_PREDICT_FALSE(!HasSpace(n)))
259   Возвращает AllocateAlignedFallback(n, policy)
261 Возвращает AllocateFromExisting(n)
```

<a id="sym-291181"></a>

## google::protobuf::internal::SerialArena::AllocateFromExisting

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 265 · function

```
void * google::protobuf::internal::SerialArena::AllocateFromExisting(size_t n)
```

AST · строки 265–272

```
266 Объявляет — void* ret = ptr_;
267 Обновляет ptr_ операцией += с n
268 Ветка препроцессора — #ifdef ADDRESS_SANITIZER
269   Вызывает ASAN_UNPOISON_MEMORY_REGION(ret, n)
271 Возвращает ret
```

<a id="sym-291182"></a>

## google::protobuf::internal::SerialArena::ReturnArrayMemory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 275 · function

```
void google::protobuf::internal::SerialArena::ReturnArrayMemory(void * p,size_t size)
```

AST · строки 275–316

```
279 Если (sizeof(void*) < 8)
280   Если (PROTOBUF_PREDICT_FALSE(size < 16))
280     Завершает вызов без значения
281 Иначе
282   Вызывает GOOGLE_DCHECK(size >= 16)
288 Объявляет — const size_t index = Bits::Log2FloorNonZero64(size) - 4;
290 Если (PROTOBUF_PREDICT_FALSE(index >= cached_block_length_))
294   Объявляет — CachedBlock** new_list = static_cast<CachedBlock**>(p);
295   Объявляет — size_t new_size = size / sizeof(CachedBlock*);
297   Вызывает std::copy(cached_blocks_, cached_blocks_ + cached_block_length_, new_list)
299   Вызывает std::fill(new_list + cached_block_length_, new_list + new_size, nullptr)
300   Записывает в cached_blocks_ значение new_list
303   Записывает в cached_block_length_ значение static_cast<uint8_t>(std::min(size_t{64}, new_size))
306   Завершает вызов без значения
309 Объявляет — auto& cached_head = cached_blocks_[index];
310 Объявляет — auto* new_node = static_cast<CachedBlock*>(p);
311 Записывает в new_node->next значение cached_head
312 Записывает в cached_head значение new_node
313 Ветка препроцессора — #ifdef ADDRESS_SANITIZER
314   Вызывает ASAN_POISON_MEMORY_REGION(p, size)
```

<a id="sym-291183"></a>

## google::protobuf::internal::SerialArena::MaybeAllocateAligned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 320 · function

```
bool google::protobuf::internal::SerialArena::MaybeAllocateAligned(size_t n,void ** out)
```

AST · строки 320–326

```
321 Вызывает GOOGLE_DCHECK_EQ(internal::AlignUpTo8(n), n)
322 Вызывает GOOGLE_DCHECK_GE(limit_, ptr_)
323 Если (PROTOBUF_PREDICT_FALSE(!HasSpace(n)))
323   Возвращает false
324 Записывает в *out значение AllocateFromExisting(n)
325 Возвращает true
```

<a id="sym-291184"></a>

## google::protobuf::internal::SerialArena::AllocateAlignedWithCleanup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 328 · function

```
std::pair<void *,CleanupNode * > google::protobuf::internal::SerialArena::AllocateAlignedWithCleanup(size_t n,const AllocationPolicy * policy)
```

AST · строки 328–335

```
330 Вызывает GOOGLE_DCHECK_EQ(internal::AlignUpTo8(n), n)
331 Если (PROTOBUF_PREDICT_FALSE(!HasSpace(n + kCleanupSize)))
332   Возвращает AllocateAlignedWithCleanupFallback(n, policy)
334 Возвращает AllocateFromExistingWithCleanupFallback(n)
```

<a id="sym-291185"></a>

## google::protobuf::internal::SerialArena::AllocateFromExistingWithCleanupFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 338 · function

```
std::pair<void *,CleanupNode * > google::protobuf::internal::SerialArena::AllocateFromExistingWithCleanupFallback(size_t n)
```

AST · строки 338–348

```
340 Объявляет — void* ret = ptr_;
341 Обновляет ptr_ операцией += с n
342 Обновляет limit_ операцией -= с kCleanupSize
343 Ветка препроцессора — #ifdef ADDRESS_SANITIZER
344   Вызывает ASAN_UNPOISON_MEMORY_REGION(ret, n)
345   Вызывает ASAN_UNPOISON_MEMORY_REGION(limit_, kCleanupSize)
347 Возвращает CreatePair(ret, reinterpret_cast<CleanupNode*>(limit_))
```

<a id="sym-291186"></a>

## google::protobuf::internal::SerialArena::AddCleanup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 351 · function

```
void google::protobuf::internal::SerialArena::AddCleanup(void * elem,void (* cleanup)(void *),const AllocationPolicy * policy)
```

AST · строки 351–356

```
353 Объявляет — auto res = AllocateAlignedWithCleanup(0, policy);
354 Записывает в res.second->elem значение elem
355 Записывает в res.second->cleanup значение cleanup
```

<a id="sym-291187"></a>

## google::protobuf::internal::SerialArena::owner

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 358 · function

```
void * google::protobuf::internal::SerialArena::owner() const
```

AST · строки 358–358

```
358 Возвращает owner_
```

<a id="sym-291188"></a>

## google::protobuf::internal::SerialArena::next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 359 · function

```
SerialArena * google::protobuf::internal::SerialArena::next() const
```

AST · строки 359–359

```
359 Возвращает next_
```

<a id="sym-291189"></a>

## google::protobuf::internal::SerialArena::set_next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 360 · function

```
void google::protobuf::internal::SerialArena::set_next(SerialArena * next)
```

Выполняет присваивание next_ из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–360

```
360 Записывает в next_ значение next
```

<a id="sym-291190"></a>

## google::protobuf::internal::SerialArena::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 368 · prototype

```
SerialArena * google::protobuf::internal::SerialArena::New(SerialArena::Memory mem,void * owner,ThreadSafeArenaStats * stats)
```

Комментарий исходника

```
Creates a new SerialArena inside mem using the remaining memory as for
future allocations.
```

<a id="sym-291191"></a>

## google::protobuf::internal::SerialArena::Free

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 372 · prototype

```
Memory google::protobuf::internal::SerialArena::Free(Deallocator deallocator)
```

Комментарий исходника

```
Free SerialArena returning the memory passed in to New
```

<a id="sym-291192"></a>

## google::protobuf::internal::SerialArena::Block::Block

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 377 · function

```
google::protobuf::internal::SerialArena::Block::Block(Block * next,size_t size)
```

AST · строки 377–377

```
377 Инициализирует — : next(next), size(size), start(nullptr)
377 Пустое тело функции.
```

<a id="sym-291193"></a>

## google::protobuf::internal::SerialArena::Block::Pointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 379 · function

```
char * google::protobuf::internal::SerialArena::Block::Pointer(size_t n)
```

AST · строки 379–382

```
380 Вызывает GOOGLE_DCHECK(n <= size)
381 Возвращает reinterpret_cast<char*>(this) + n
```

<a id="sym-291194"></a>

## google::protobuf::internal::SerialArena::SerialArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 421 · prototype

```
google::protobuf::internal::SerialArena::SerialArena(Block * b,void * owner,ThreadSafeArenaStats * stats)
```

Комментарий исходника

```
Constructor is private as only New() should be used.
```

<a id="sym-291195"></a>

## google::protobuf::internal::SerialArena::AllocateAlignedFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 422 · prototype

```
void * google::protobuf::internal::SerialArena::AllocateAlignedFallback(size_t n,const AllocationPolicy * policy)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 259](symbols-0292.md#sym-291180)

<a id="sym-291196"></a>

## google::protobuf::internal::SerialArena::AllocateAlignedWithCleanupFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 423 · prototype

```
std::pair<void *,CleanupNode * > google::protobuf::internal::SerialArena::AllocateAlignedWithCleanupFallback(size_t n,const AllocationPolicy * policy)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 332](symbols-0292.md#sym-291184)

<a id="sym-291197"></a>

## google::protobuf::internal::SerialArena::AllocateNewBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 425 · prototype

```
void google::protobuf::internal::SerialArena::AllocateNewBlock(size_t n,const AllocationPolicy * policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-291198"></a>

## google::protobuf::internal::SerialArena::CreatePair

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 427 · function

```
std::pair<void *,CleanupNode * > google::protobuf::internal::SerialArena::CreatePair(void * ptr,CleanupNode * node)
```

AST · строки 427–429

```
428 Возвращает {ptr, node}
```

<a id="sym-291199"></a>

## google::protobuf::internal::MessageOwned::MessageOwned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 440 · prototype

```
google::protobuf::internal::MessageOwned::MessageOwned()
```

Явное объявление · строки 440–440

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-291200"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 451 · function

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 451–451

```
451 Вызывает Init()
```

<a id="sym-291201"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 454 · function

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena(internal::MessageOwned)
```

AST · строки 454–456

```
454 Инициализирует — : tag_and_id_(kMessageOwnedArena)
455 Вызывает Init()
```

<a id="sym-291202"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 458 · function

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena(char * mem,size_t size)
```

Передаёт управление InitializeFrom с аргументами mem, size. Сам вызов записан как отдельная инструкция.

AST · строки 458–458

```
458 Вызывает InitializeFrom(mem, size)
```

<a id="sym-291203"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 460 · function

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena(void * mem,size_t size,const AllocationPolicy & policy)
```

Передаёт управление InitializeWithPolicy с аргументами mem, size, policy. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает InitializeWithPolicy(mem, size, policy)
```

<a id="sym-291204"></a>

## google::protobuf::internal::ThreadSafeArena::~ThreadSafeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 469 · prototype

```
google::protobuf::internal::ThreadSafeArena::~ThreadSafeArena()
```

Комментарий исходника

```
Destructor deletes all owned heap allocated objects, and destructs objects
that have non-trivial destructors, except for proto2 message objects whose
destructors can be skipped. Also, frees all blocks except the initial block
if it was passed in.
```

<a id="sym-291205"></a>

## google::protobuf::internal::ThreadSafeArena::Reset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 471 · prototype

```
uint64_t google::protobuf::internal::ThreadSafeArena::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-291206"></a>

## google::protobuf::internal::ThreadSafeArena::SpaceAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 473 · prototype

```
uint64_t google::protobuf::internal::ThreadSafeArena::SpaceAllocated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291207"></a>

## google::protobuf::internal::ThreadSafeArena::SpaceUsed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 474 · prototype

```
uint64_t google::protobuf::internal::ThreadSafeArena::SpaceUsed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291208"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateAligned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 477 · function

```
void * google::protobuf::internal::ThreadSafeArena::AllocateAligned(size_t n,const std::type_info * type)
```

AST · строки 477–485

```
478 Объявляет — SerialArena* arena;
479 Если (PROTOBUF_PREDICT_TRUE(!alloc_policy_.should_record_allocs() && GetSerialArenaFast(&arena)))
481   Возвращает arena->AllocateAligned<alloc_client>(n, AllocPolicy())
482 Иначе
483   Возвращает AllocateAlignedFallback(n, type)
```

<a id="sym-291209"></a>

## google::protobuf::internal::ThreadSafeArena::ReturnArrayMemory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 487 · function

```
void google::protobuf::internal::ThreadSafeArena::ReturnArrayMemory(void * p,size_t size)
```

AST · строки 487–492

```
488 Объявляет — SerialArena* arena;
489 Если (PROTOBUF_PREDICT_TRUE(GetSerialArenaFast(&arena)))
490   Вызывает arena->ReturnArrayMemory(p, size)
```

<a id="sym-291210"></a>

## google::protobuf::internal::ThreadSafeArena::MaybeAllocateAligned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 499 · function

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::ThreadSafeArena::MaybeAllocateAligned(size_t n,void ** out)
```

AST · строки 499–506

```
500 Объявляет — SerialArena* a;
501 Если (PROTOBUF_PREDICT_TRUE(!alloc_policy_.should_record_allocs() && GetSerialArenaFromThreadCache(&a)))
503   Возвращает a->MaybeAllocateAligned(n, out)
505 Возвращает false
```

<a id="sym-291211"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateAlignedWithCleanup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 508 · prototype

```
std::pair<void *,SerialArena::CleanupNode * > google::protobuf::internal::ThreadSafeArena::AllocateAlignedWithCleanup(size_t n,const std::type_info * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-291212"></a>

## google::protobuf::internal::ThreadSafeArena::AddCleanup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 512 · prototype

```
void google::protobuf::internal::ThreadSafeArena::AddCleanup(void * elem,void (* cleanup)(void *))
```

Комментарий исходника

```
Add object pointer and cleanup function pointer to the list.
```

<a id="sym-291213"></a>

## google::protobuf::internal::ThreadSafeArena::IsMessageOwned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 515 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::ThreadSafeArena::IsMessageOwned() const
```

AST · строки 515–517

```
516 Возвращает tag_and_id_ & kMessageOwnedArena
```

<a id="sym-291214"></a>

## google::protobuf::internal::ThreadSafeArena::AllocPolicy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 533 · function

```
const AllocationPolicy * google::protobuf::internal::ThreadSafeArena::AllocPolicy() const
```

Возвращает результат alloc_policy_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает alloc_policy_.get()
```

<a id="sym-291215"></a>

## google::protobuf::internal::ThreadSafeArena::InitializeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 534 · prototype

```
void google::protobuf::internal::ThreadSafeArena::InitializeFrom(void * mem,size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 458](symbols-0292.md#sym-291202)

<a id="sym-291216"></a>

## google::protobuf::internal::ThreadSafeArena::InitializeWithPolicy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 535 · prototype

```
void google::protobuf::internal::ThreadSafeArena::InitializeWithPolicy(void * mem,size_t size,AllocationPolicy policy)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 462](symbols-0292.md#sym-291203)

<a id="sym-291217"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateAlignedFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 536 · prototype

```
void * google::protobuf::internal::ThreadSafeArena::AllocateAlignedFallback(size_t n,const std::type_info * type)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 483](symbols-0292.md#sym-291208)

<a id="sym-291218"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateAlignedWithCleanupFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 538 · prototype

```
std::pair<void *,SerialArena::CleanupNode * > google::protobuf::internal::ThreadSafeArena::AllocateAlignedWithCleanupFallback(size_t n,const std::type_info * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-291219"></a>

## google::protobuf::internal::ThreadSafeArena::Init

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 540 · prototype

```
void google::protobuf::internal::ThreadSafeArena::Init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 451](symbols-0292.md#sym-291200) · [строка 455](symbols-0292.md#sym-291201)

<a id="sym-291220"></a>

## google::protobuf::internal::ThreadSafeArena::SetInitialBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 541 · prototype

```
void google::protobuf::internal::ThreadSafeArena::SetInitialBlock(void * mem,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-291221"></a>

## google::protobuf::internal::ThreadSafeArena::CleanupList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 544 · prototype

```
void google::protobuf::internal::ThreadSafeArena::CleanupList()
```

Комментарий исходника

```
Delete or Destruct all objects owned by the arena.
```

<a id="sym-291222"></a>

## google::protobuf::internal::ThreadSafeArena::LifeCycleId

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 546 · function

```
uint64_t google::protobuf::internal::ThreadSafeArena::LifeCycleId() const
```

AST · строки 546–548

```
547 Возвращает tag_and_id_ & ~kMessageOwnedArena
```

<a id="sym-291223"></a>

## google::protobuf::internal::ThreadSafeArena::CacheSerialArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 550 · function

```
void google::protobuf::internal::ThreadSafeArena::CacheSerialArena(SerialArena * serial)
```

AST · строки 550–558

```
551 Записывает в thread_cache().last_serial_arena значение serial
552 Записывает в thread_cache().last_lifecycle_id_seen значение tag_and_id_
557 Вызывает hint_.store(serial, std::memory_order_release)
```

<a id="sym-291224"></a>

## google::protobuf::internal::ThreadSafeArena::GetSerialArenaFast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 560 · function

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::ThreadSafeArena::GetSerialArenaFast(SerialArena ** arena)
```

AST · строки 560–572

```
561 Если (GetSerialArenaFromThreadCache(arena))
561   Возвращает true
565 Объявляет — ThreadCache* tc = &thread_cache();
566 Объявляет — SerialArena* serial = hint_.load(std::memory_order_acquire);
567 Если (PROTOBUF_PREDICT_TRUE(serial != NULL && serial->owner() == tc))
568   Записывает в *arena значение serial
569   Возвращает true
571 Возвращает false
```

<a id="sym-291225"></a>

## google::protobuf::internal::ThreadSafeArena::GetSerialArenaFromThreadCache

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 574 · function

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::ThreadSafeArena::GetSerialArenaFromThreadCache(SerialArena ** arena)
```

AST · строки 574–585

```
579 Объявляет — ThreadCache* tc = &thread_cache();
580 Если (PROTOBUF_PREDICT_TRUE(tc->last_lifecycle_id_seen == tag_and_id_))
581   Записывает в *arena значение tc->last_serial_arena
582   Возвращает true
584 Возвращает false
```

<a id="sym-291226"></a>

## google::protobuf::internal::ThreadSafeArena::GetSerialArenaFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 586 · prototype

```
SerialArena * google::protobuf::internal::ThreadSafeArena::GetSerialArenaFallback(void * me)
```

Реализация для этой записи пока не установлена.

<a id="sym-291227"></a>

## google::protobuf::internal::ThreadSafeArena::PerSerialArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 589 · function

```
void google::protobuf::internal::ThreadSafeArena::PerSerialArena(Functor fn)
```

AST · строки 589–595

```
592 Объявляет — SerialArena* serial = threads_.load(std::memory_order_relaxed);
594 Цикл — for (; serial; serial = serial->next())
594   Вызывает fn(serial)
```

<a id="sym-291228"></a>

## google::protobuf::internal::ThreadSafeArena::Free

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 600 · prototype

```
SerialArena::Memory google::protobuf::internal::ThreadSafeArena::Free(size_t * space_allocated)
```

Комментарий исходника

```
Releases all memory except the first block which it returns. The first
block might be owned by the user and thus need some extra checks before
deleting.
```

<a id="sym-291229"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadCache::ThreadCache

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 610 · function

```
google::protobuf::internal::ThreadSafeArena::ThreadCache::ThreadCache()
```

AST · строки 610–613

```
611 Инициализирует — : next_lifecycle_id(0), last_lifecycle_id_seen(-1), last_serial_arena(NULL)
613 Пустое тело функции.
```

<a id="sym-291230"></a>

## google::protobuf::internal::ThreadSafeArena::thread_cache

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 643 · prototype

```
ThreadCache & google::protobuf::internal::ThreadSafeArena::thread_cache()
```

[Разбор связанной реализации](symbols-0292.md#sym-291232)

Комментарий исходника

```
iOS does not support __thread keyword so we use a custom thread local
storage class we implemented.
```

<a id="sym-291231"></a>

## google::protobuf::internal::ThreadSafeArena::thread_cache

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 647 · prototype

```
ThreadCache & google::protobuf::internal::ThreadSafeArena::thread_cache()
```

[Разбор связанной реализации](symbols-0292.md#sym-291232)

Комментарий исходника

```
Thread local variables cannot be exposed through DLL interface but we can
wrap them in static functions.
```

<a id="sym-291232"></a>

## google::protobuf::internal::ThreadSafeArena::thread_cache

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 650 · function

```
ThreadCache & google::protobuf::internal::ThreadSafeArena::thread_cache()
```

Границы Ctags · строки 650–650

```
650 Возвращает thread_cache_
```

<a id="sym-291233"></a>

## google::protobuf::internal::ThreadSafeArena::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 655 · prototype

```
google::protobuf::internal::ThreadSafeArena::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ThreadSafeArena)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291234"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 658 · prototype

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena(ThreadSafeArena &&)
```

Явное объявление · строки 658–658

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-291235"></a>

## google::protobuf::internal::ThreadSafeArena::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arena_impl.h, строка 659 · prototype

```
ThreadSafeArena & google::protobuf::internal::ThreadSafeArena::operator =(ThreadSafeArena &&)
```

Явное объявление · строки 659–659

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-291236"></a>

## google::protobuf::internal::LazyString::get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 84 · function

```
const std::string & google::protobuf::internal::LazyString::get() const
```

Границы Ctags · строки 84–89

```
86 Объявляет — auto* res = inited_.load(std::memory_order_acquire);
87 Если (PROTOBUF_PREDICT_FALSE(res == nullptr))
87   Возвращает Init()
88 Возвращает *res
```

<a id="sym-291237"></a>

## google::protobuf::internal::LazyString::Init

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 94 · prototype

```
const std::string & google::protobuf::internal::LazyString::Init() const
```

Комментарий исходника

```
Initialize the string in `string_buf_`, update `inited_` and return it.
We return it here to avoid having to read it again in the inlined code.
```

<a id="sym-291238"></a>

## google::protobuf::internal::TaggedStringPtr::TaggedStringPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 132 · prototype

```
google::protobuf::internal::TaggedStringPtr::TaggedStringPtr()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-291239"></a>

## google::protobuf::internal::TaggedStringPtr::TaggedStringPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 133 · function

```
google::protobuf::internal::TaggedStringPtr::TaggedStringPtr(ExplicitlyConstructedArenaString * ptr)
```

AST · строки 133–134

```
134 Инициализирует — : ptr_(ptr)
134 Пустое тело функции.
```

<a id="sym-291240"></a>

## google::protobuf::internal::TaggedStringPtr::SetDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 138 · function

```
const std::string * google::protobuf::internal::TaggedStringPtr::SetDefault(const std::string * p)
```

AST · строки 138–140

```
139 Возвращает TagAs(kDefault, const_cast<std::string*>(p))
```

<a id="sym-291241"></a>

## google::protobuf::internal::TaggedStringPtr::SetAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 145 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::SetAllocated(std::string * p)
```

Возвращает результат TagAs с аргументами kAllocated, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–147

```
146 Возвращает TagAs(kAllocated, p)
```

<a id="sym-291242"></a>

## google::protobuf::internal::TaggedStringPtr::SetFixedSizeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 152 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::SetFixedSizeArena(std::string * p)
```

Возвращает результат TagAs с аргументами kFixedSizeArena, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–154

```
153 Возвращает TagAs(kFixedSizeArena, p)
```

<a id="sym-291243"></a>

## google::protobuf::internal::TaggedStringPtr::SetMutableArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 159 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::SetMutableArena(std::string * p)
```

Возвращает результат TagAs с аргументами kMutableArena, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–161

```
160 Возвращает TagAs(kMutableArena, p)
```

<a id="sym-291244"></a>

## google::protobuf::internal::TaggedStringPtr::IsMutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 164 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsMutable() const
```

AST · строки 164–164

```
164 Возвращает as_int() & kMutableBit
```

<a id="sym-291245"></a>

## google::protobuf::internal::TaggedStringPtr::IsDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 167 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsDefault() const
```

AST · строки 167–167

```
167 Возвращает (as_int() & kMask) == kDefault
```

<a id="sym-291246"></a>

## google::protobuf::internal::TaggedStringPtr::IsAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 170 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsAllocated() const
```

AST · строки 170–170

```
170 Возвращает as_int() & kAllocatedBit
```

<a id="sym-291247"></a>

## google::protobuf::internal::TaggedStringPtr::IsArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 174 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsArena() const
```

AST · строки 174–174

```
174 Возвращает as_int() & kArenaBit
```

<a id="sym-291248"></a>

## google::protobuf::internal::TaggedStringPtr::IsFixedSizeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 177 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsFixedSizeArena() const
```

AST · строки 177–179

```
178 Возвращает (as_int() & kMask) == kFixedSizeArena
```

<a id="sym-291249"></a>

## google::protobuf::internal::TaggedStringPtr::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 182 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::Get() const
```

AST · строки 182–184

```
183 Возвращает reinterpret_cast<std::string*>(as_int() & ~kMask)
```

<a id="sym-291250"></a>

## google::protobuf::internal::TaggedStringPtr::IsNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 189 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsNull()
```

Результат определяет оператор == для левого операнда ptr_ и правого операнда nullptr.

AST · строки 189–189

```
189 Возвращает ptr_ == nullptr
```

<a id="sym-291251"></a>

## google::protobuf::internal::TaggedStringPtr::assert_aligned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 192 · function

```
void google::protobuf::internal::TaggedStringPtr::assert_aligned(const void * p)
```

AST · строки 192–194

```
193 Вызывает GOOGLE_DCHECK_EQ(reinterpret_cast<uintptr_t>(p) & kMask, 0UL)
```

<a id="sym-291252"></a>

## google::protobuf::internal::TaggedStringPtr::TagAs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 196 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::TagAs(Type type,std::string * p)
```

AST · строки 196–201

```
197 Вызывает GOOGLE_DCHECK(p != nullptr)
198 Вызывает assert_aligned(p)
199 Записывает в ptr_ значение reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(p) | type)
200 Возвращает p
```

<a id="sym-291253"></a>

## google::protobuf::internal::TaggedStringPtr::as_int

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 203 · function

```
uintptr_t google::protobuf::internal::TaggedStringPtr::as_int() const
```

AST · строки 203–203

```
203 Возвращает reinterpret_cast<uintptr_t>(ptr_)
```

<a id="sym-291254"></a>

## google::protobuf::internal::ArenaStringPtr::ArenaStringPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 230 · prototype

```
google::protobuf::internal::ArenaStringPtr::ArenaStringPtr()
```

Явное объявление · строки 230–230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-291255"></a>

## google::protobuf::internal::ArenaStringPtr::ArenaStringPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 231 · function

```
google::protobuf::internal::ArenaStringPtr::ArenaStringPtr(ExplicitlyConstructedArenaString * default_value,ConstantInitialized)
```

AST · строки 231–233

```
233 Инициализирует — : tagged_ptr_(default_value)
233 Пустое тело функции.
```

<a id="sym-291256"></a>

## google::protobuf::internal::ArenaStringPtr::InitDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 240 · prototype

```
void google::protobuf::internal::ArenaStringPtr::InitDefault()
```

[Разбор связанной реализации](symbols-0292.md#sym-291287)

Комментарий исходника

```
Called from generated code / reflection runtime only. Resets value to point
to a default string pointer, with the semantics that this ArenaStringPtr
does not own the pointed-to memory. Disregards initial value of ptr_ (so
this is the *ONLY* safe method to call after construction or when
reinitializing after becoming the active field in a oneof union).
```

<a id="sym-291257"></a>

## google::protobuf::internal::ArenaStringPtr::InitExternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 245 · prototype

```
void google::protobuf::internal::ArenaStringPtr::InitExternal(const std::string * str)
```

[Разбор связанной реализации](symbols-0292.md#sym-291288)

Комментарий исходника

```
Similar to `InitDefault` except that it allows the default value to be
initialized to an externally owned string. This method is called from
parsing code. `str` must not be null and outlive this instance.
```

<a id="sym-291258"></a>

## google::protobuf::internal::ArenaStringPtr::InitAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 253 · prototype

```
void google::protobuf::internal::ArenaStringPtr::InitAllocated(std::string * str,Arena * arena)
```

[Разбор связанной реализации](symbols-0292.md#sym-291289)

Комментарий исходника

```
Called from generated code / reflection runtime only. Resets the value of
this instances to the heap allocated value in `str`. `str` must not be
null. Invokes `arena->Own(str)` to transfer ownership into the arena if
`arena` is not null, else, `str` will be owned by ArenaStringPtr. This
function should only be used to initialize a ArenaStringPtr or on an
instance known to not carry any heap allocated value.
```

<a id="sym-291259"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 255 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(ConstStringParam value,Arena * arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 410](symbols-0292.md#sym-291292) · [строка 414](symbols-0292.md#sym-291293) · [строка 418](symbols-0292.md#sym-291294) · [строка 422](symbols-0292.md#sym-291295)

<a id="sym-291260"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 256 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(std::string && value,Arena * arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 410](symbols-0292.md#sym-291292) · [строка 414](symbols-0292.md#sym-291293) · [строка 418](symbols-0292.md#sym-291294) · [строка 422](symbols-0292.md#sym-291295)

<a id="sym-291261"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 257 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(const char * s,Arena * arena)
```

[Разбор связанной реализации](symbols-0292.md#sym-291290)

<a id="sym-291262"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 258 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(const char * s,size_t n,Arena * arena)
```

[Разбор связанной реализации](symbols-0292.md#sym-291291)

<a id="sym-291263"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 260 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(ConstStringParam value,Arena * arena)
```

[Разбор связанной реализации](symbols-0292.md#sym-291292)

<a id="sym-291264"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 261 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(std::string && value,Arena * arena)
```

[Разбор связанной реализации](symbols-0292.md#sym-291293)

<a id="sym-291265"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 262 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const char * s,Arena * arena)
```

[Разбор связанной реализации](symbols-0292.md#sym-291294)

<a id="sym-291266"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 263 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const void * p,size_t n,Arena * arena)
```

[Разбор связанной реализации](symbols-0292.md#sym-291295)

<a id="sym-291267"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 266 · function

```
void google::protobuf::internal::ArenaStringPtr::Set(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena)
```

AST · строки 266–269

```
268 Вызывает Set(const_string_ref.get(), arena)
```

<a id="sym-291268"></a>

## google::protobuf::internal::ArenaStringPtr::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 275 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::Mutable(Arena * arena)
```

Комментарий исходника

```
Returns a mutable std::string reference.
The version accepting a `LazyString` value is used in the generated code to
initialize mutable copies for fields with a non-empty default where the
default value is lazily initialized.
```

<a id="sym-291269"></a>

## google::protobuf::internal::ArenaStringPtr::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 276 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::Mutable(const LazyString & default_value,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-291270"></a>

## google::protobuf::internal::ArenaStringPtr::MutableNoCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 285 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::MutableNoCopy(Arena * arena)
```

Комментарий исходника

```
Gets a mutable pointer with unspecified contents.
This function is identical to Mutable(), except it is optimized for the
case where the caller is not interested in the current contents. For
example, if the current field is not mutable, it will re-initialize the
value with an empty string rather than a (non-empty) default value.
Likewise, if the current value is a fixed size arena string with contents,
it will be initialized into an empty mutable arena string.
```

<a id="sym-291271"></a>

## google::protobuf::internal::ArenaStringPtr::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 288 · function

```
PROTOBUF_NDEBUG_INLINE const std::string & google::protobuf::internal::ArenaStringPtr::Get() const
```

Границы Ctags · строки 288–291

```
290 Возвращает *tagged_ptr_.Get()
```

<a id="sym-291272"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeGetPointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 295 · function

```
PROTOBUF_NDEBUG_INLINE const std::string * google::protobuf::internal::ArenaStringPtr::UnsafeGetPointer() const
```

Возвращает результат tagged_ptr_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает tagged_ptr_.Get()
```

<a id="sym-291273"></a>

## google::protobuf::internal::ArenaStringPtr::Release

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 304 · prototype

```
PROTOBUF_NODISCARD std::string * google::protobuf::internal::ArenaStringPtr::Release()
```

Комментарий исходника

```
Release returns a std::string* instance that is heap-allocated and is not
Own()'d by any arena. If the field is not set, this returns nullptr. The
caller retains ownership. Clears this field back to the default state.
Used to implement release_<field>() methods on generated classes.
```

<a id="sym-291274"></a>

## google::protobuf::internal::ArenaStringPtr::SetAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 309 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetAllocated(std::string * value,Arena * arena)
```

Комментарий исходника

```
Takes a std::string that is heap-allocated, and takes ownership. The
std::string's destructor is registered with the arena. Used to implement
set_allocated_<field> in generated classes.
```

<a id="sym-291275"></a>

## google::protobuf::internal::ArenaStringPtr::Destroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 312 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Destroy()
```

Комментарий исходника

```
Frees storage (if not on an arena).
```

<a id="sym-291276"></a>

## google::protobuf::internal::ArenaStringPtr::ClearToEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 318 · prototype

```
void google::protobuf::internal::ArenaStringPtr::ClearToEmpty()
```

Комментарий исходника

```
Clears content, but keeps allocated std::string, to avoid the overhead of
heap operations. After this returns, the content (as seen by the user) will
always be the empty std::string. Assumes that |default_value| is an empty
std::string.
```

<a id="sym-291277"></a>

## google::protobuf::internal::ArenaStringPtr::ClearNonDefaultToEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 322 · prototype

```
void google::protobuf::internal::ArenaStringPtr::ClearNonDefaultToEmpty()
```

[Разбор связанной реализации](symbols-0292.md#sym-291298)

Комментарий исходника

```
Clears content, assuming that the current value is not the empty
string default.
```

<a id="sym-291278"></a>

## google::protobuf::internal::ArenaStringPtr::ClearToDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 327 · prototype

```
void google::protobuf::internal::ArenaStringPtr::ClearToDefault(const LazyString & default_value,::google::protobuf::Arena * arena)
```

Комментарий исходника

```
Clears content, but keeps allocated std::string if arena != nullptr, to
avoid the overhead of heap operations. After this returns, the content
(as seen by the user) will always be equal to |default_value|.
```

<a id="sym-291279"></a>

## google::protobuf::internal::ArenaStringPtr::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 332 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::ArenaStringPtr::InternalSwap(ArenaStringPtr * rhs,Arena * rhs_arena,ArenaStringPtr * lhs,Arena * lhs_arena)
```

[Разбор связанной реализации](symbols-0292.md#sym-291296)

Комментарий исходника

```
Swaps internal pointers. Arena-safety semantics: this is guarded by the
logic in Swap()/UnsafeArenaSwap() at the message level, so this method is
'unsafe' if called directly.
```

<a id="sym-291280"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeSetTaggedPointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 339 · function

```
void google::protobuf::internal::ArenaStringPtr::UnsafeSetTaggedPointer(TaggedStringPtr value)
```

Выполняет присваивание tagged_ptr_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–339

```
339 Записывает в tagged_ptr_ значение value
```

<a id="sym-291281"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeMutablePointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 343 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::UnsafeMutablePointer()
```

[Разбор связанной реализации](symbols-0292.md#sym-291299)

Комментарий исходника

```
Generated code only! An optimization, in certain cases the generated
code is certain we can obtain a std::string with no default checks and
tag tests.
```

<a id="sym-291282"></a>

## google::protobuf::internal::ArenaStringPtr::IsDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 346 · function

```
bool google::protobuf::internal::ArenaStringPtr::IsDefault() const
```

Возвращает результат tagged_ptr_.IsDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает tagged_ptr_.IsDefault()
```

<a id="sym-291283"></a>

## google::protobuf::internal::ArenaStringPtr::NewString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 350 · function

```
std::string * google::protobuf::internal::ArenaStringPtr::NewString(Arena * arena,Args &&...args)
```

AST · строки 350–358

```
351 Если (arena == nullptr)
352   Объявляет — auto* s = new std::string(std::forward<Args>(args)...);
353   Возвращает tagged_ptr_.SetAllocated(s)
354 Иначе
355   Объявляет — auto* s = Arena::Create<std::string>(arena, std::forward<Args>(args)...);
356   Возвращает tagged_ptr_.SetMutableArena(s)
```

<a id="sym-291284"></a>

## google::protobuf::internal::ArenaStringPtr::IsFixedSizeArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 362 · function

```
bool google::protobuf::internal::ArenaStringPtr::IsFixedSizeArena() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 362–362

```
362 Возвращает false
```

<a id="sym-291285"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeShallowSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 366 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::ArenaStringPtr::UnsafeShallowSwap(ArenaStringPtr * rhs,ArenaStringPtr * lhs)
```

Передаёт управление std::swap с аргументами lhs->tagged_ptr_, rhs->tagged_ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает std::swap(lhs->tagged_ptr_, rhs->tagged_ptr_)
```

<a id="sym-291286"></a>

## google::protobuf::internal::ArenaStringPtr::MutableSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 379 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::MutableSlow(::google::protobuf::Arena * arena,const Lazy &...lazy_default)
```

Комментарий исходника

```
MutableSlow requires that !IsString() || IsDefault
Variadic to support 0 args for empty default and 1 arg for LazyString.
```

<a id="sym-291287"></a>

## google::protobuf::internal::ArenaStringPtr::InitDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 384 · function

```
void google::protobuf::internal::ArenaStringPtr::InitDefault()
```

AST · строки 384–386

```
385 Записывает в tagged_ptr_ значение TaggedStringPtr(&fixed_address_empty_string)
```

<a id="sym-291288"></a>

## google::protobuf::internal::ArenaStringPtr::InitExternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 388 · function

```
void google::protobuf::internal::ArenaStringPtr::InitExternal(const std::string * str)
```

Передаёт управление tagged_ptr_.SetDefault с аргументами str. Сам вызов записан как отдельная инструкция.

AST · строки 388–390

```
389 Вызывает tagged_ptr_.SetDefault(str)
```

<a id="sym-291289"></a>

## google::protobuf::internal::ArenaStringPtr::InitAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 392 · function

```
void google::protobuf::internal::ArenaStringPtr::InitAllocated(std::string * str,Arena * arena)
```

AST · строки 392–399

```
393 Если (arena != nullptr)
394   Вызывает tagged_ptr_.SetMutableArena(str)
395   Вызывает arena->Own(str)
396 Иначе
397   Вызывает tagged_ptr_.SetAllocated(str)
```

<a id="sym-291290"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 401 · function

```
void google::protobuf::internal::ArenaStringPtr::Set(const char * s,Arena * arena)
```

Передаёт управление Set с аргументами ConstStringParam{s}, arena. Сам вызов записан как отдельная инструкция.

AST · строки 401–403

```
402 Вызывает Set(ConstStringParam{s}, arena)
```

<a id="sym-291291"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 405 · function

```
void google::protobuf::internal::ArenaStringPtr::Set(const char * s,size_t n,Arena * arena)
```

Передаёт управление Set с аргументами ConstStringParam{s, n}, arena. Сам вызов записан как отдельная инструкция.

AST · строки 405–407

```
406 Вызывает Set(ConstStringParam{s, n}, arena)
```

<a id="sym-291292"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 409 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(ConstStringParam value,Arena * arena)
```

Передаёт управление Set с аргументами value, arena. Сам вызов записан как отдельная инструкция.

AST · строки 409–411

```
410 Вызывает Set(value, arena)
```

<a id="sym-291293"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 413 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(std::string && value,Arena * arena)
```

AST · строки 413–415

```
414 Вызывает Set(std::move(value), arena)
```

<a id="sym-291294"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 417 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const char * s,Arena * arena)
```

Передаёт управление Set с аргументами s, arena. Сам вызов записан как отдельная инструкция.

AST · строки 417–419

```
418 Вызывает Set(s, arena)
```

<a id="sym-291295"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 421 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const void * p,size_t n,Arena * arena)
```

AST · строки 421–423

```
422 Вызывает Set(ConstStringParam{static_cast<const char*>(p), n}, arena)
```

<a id="sym-291296"></a>

## google::protobuf::internal::ArenaStringPtr::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 426 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::ArenaStringPtr::InternalSwap(ArenaStringPtr * rhs,Arena * rhs_arena,ArenaStringPtr * lhs,Arena * lhs_arena)
```

AST · строки 426–453

```
430 Операция — (void)rhs_arena
431 Операция — (void)lhs_arena
432 Вызывает std::swap(lhs->tagged_ptr_, rhs->tagged_ptr_)
433 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
434   Объявляет — auto force_realloc = [](ArenaStringPtr* p, Arena* arena) { if (p->IsDefault()) return; std::string* old_value = p->tagged_ptr_.Get(); std::string* new_value = p->IsFixedSizeArena() ? Arena::Create<std::string>(arena, *old_value) : Arena::Create<std::string>(arena, std::move(*old_value)); if (arena == nullptr) { delete old_value; p->tagged_ptr_.SetAllocated(new_value); } else { p->tagged_ptr_.SetMutableArena(new_value); } };
450   Вызывает force_realloc(lhs, rhs_arena)
451   Вызывает force_realloc(rhs, lhs_arena)
```

<a id="sym-291297"></a>

## google::protobuf::internal::ArenaStringPtr::InternalSwap::__anon903af9380202

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 434 · function

```
google::protobuf::internal::ArenaStringPtr::InternalSwap::__anon903af9380202(ArenaStringPtr* p, Arena* arena)
```

Лямбда AST · строки 434–447

```
434 Захват лямбды — []
435 Если (p->IsDefault())
435   Завершает вызов без значения
436 Объявляет — std::string* old_value = p->tagged_ptr_.Get();
437 Объявляет — std::string* new_value = p->IsFixedSizeArena() ? Arena::Create<std::string>(arena, *old_value) : Arena::Create<std::string>(arena, std::move(*old_value));
441 Если (arena == nullptr)
442   Операция — delete old_value
443   Вызывает p->tagged_ptr_.SetAllocated(new_value)
444 Иначе
445   Вызывает p->tagged_ptr_.SetMutableArena(new_value)
```

<a id="sym-291298"></a>

## google::protobuf::internal::ArenaStringPtr::ClearNonDefaultToEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 455 · function

```
void google::protobuf::internal::ArenaStringPtr::ClearNonDefaultToEmpty()
```

AST · строки 455–458

```
457 Вызывает tagged_ptr_.Get()->clear()
```

<a id="sym-291299"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeMutablePointer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenastring.h, строка 460 · function

```
std::string * google::protobuf::internal::ArenaStringPtr::UnsafeMutablePointer()
```

AST · строки 460–464

```
461 Вызывает GOOGLE_DCHECK(tagged_ptr_.IsMutable())
462 Вызывает GOOGLE_DCHECK(tagged_ptr_.Get() != nullptr)
463 Возвращает tagged_ptr_.Get()
```

<a id="sym-291300"></a>

## google::protobuf::internal::RecordResetSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 48 · prototype

```
void google::protobuf::internal::RecordResetSlow(ThreadSafeArenaStats * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-291301"></a>

## google::protobuf::internal::RecordAllocateSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 49 · prototype

```
void google::protobuf::internal::RecordAllocateSlow(ThreadSafeArenaStats * info,size_t requested,size_t allocated,size_t wasted)
```

Реализация для этой записи пока не установлена.

<a id="sym-291302"></a>

## google::protobuf::internal::ThreadSafeArenaStats::ThreadSafeArenaStats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 57 · prototype

```
google::protobuf::internal::ThreadSafeArenaStats::ThreadSafeArenaStats()
```

Комментарий исходника

```
Constructs the object but does not fill in any fields.
```

<a id="sym-291303"></a>

## google::protobuf::internal::ThreadSafeArenaStats::~ThreadSafeArenaStats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 58 · prototype

```
google::protobuf::internal::ThreadSafeArenaStats::~ThreadSafeArenaStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-291304"></a>

## google::protobuf::internal::ThreadSafeArenaStats::PrepareForSampling

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 62 · prototype

```
void google::protobuf::internal::ThreadSafeArenaStats::PrepareForSampling()
```

Комментарий исходника

```
Puts the object into a clean state, fills in the logically `const` members,
blocking for any readers that are currently sampling the object.
```

<a id="sym-291305"></a>

## google::protobuf::internal::ThreadSafeArenaStats::RecordAllocateStats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 85 · function

```
void google::protobuf::internal::ThreadSafeArenaStats::RecordAllocateStats(ThreadSafeArenaStats * info,size_t requested,size_t allocated,size_t wasted)
```

AST · строки 85–89

```
87 Если (PROTOBUF_PREDICT_TRUE(info == nullptr))
87   Завершает вызов без значения
88 Вызывает RecordAllocateSlow(info, requested, allocated, wasted)
```

<a id="sym-291306"></a>

## google::protobuf::internal::SampleSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 92 · prototype

```
ThreadSafeArenaStats * google::protobuf::internal::SampleSlow(int64_t * next_sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-291307"></a>

## google::protobuf::internal::UnsampleSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 93 · prototype

```
void google::protobuf::internal::UnsampleSlow(ThreadSafeArenaStats * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-291308"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 97 · prototype

```
google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-291309"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 98 · function

```
google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle(ThreadSafeArenaStats * info)
```

AST · строки 98–99

```
99 Инициализирует — : info_(info)
99 Пустое тело функции.
```

<a id="sym-291310"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::~ThreadSafeArenaStatsHandle

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 101 · function

```
google::protobuf::internal::ThreadSafeArenaStatsHandle::~ThreadSafeArenaStatsHandle()
```

AST · строки 101–104

```
102 Если (PROTOBUF_PREDICT_TRUE(info_ == nullptr))
102   Завершает вызов без значения
103 Вызывает UnsampleSlow(info_)
```

<a id="sym-291311"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 106 · function

```
google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle(ThreadSafeArenaStatsHandle && other)
```

AST · строки 106–107

```
107 Инициализирует — : info_(absl::exchange(other.info_, nullptr))
107 Пустое тело функции.
```

<a id="sym-291312"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 109 · function

```
ThreadSafeArenaStatsHandle & google::protobuf::internal::ThreadSafeArenaStatsHandle::operator =(ThreadSafeArenaStatsHandle && other)
```

Границы Ctags · строки 109–116

```
111 Если (PROTOBUF_PREDICT_FALSE(info_ != nullptr))
112   Вызывает UnsampleSlow(info_)
114 Записывает в info_ значение absl::exchange(other.info_, nullptr)
115 Возвращает *this
```

<a id="sym-291313"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::RecordReset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 118 · function

```
void google::protobuf::internal::ThreadSafeArenaStatsHandle::RecordReset()
```

AST · строки 118–121

```
119 Если (PROTOBUF_PREDICT_TRUE(info_ == nullptr))
119   Завершает вызов без значения
120 Вызывает RecordResetSlow(info_)
```

<a id="sym-291314"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::MutableStats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 123 · function

```
ThreadSafeArenaStats * google::protobuf::internal::ThreadSafeArenaStatsHandle::MutableStats()
```

AST · строки 123–123

```
123 Возвращает info_
```

<a id="sym-291315"></a>

## google::protobuf::internal::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 125 · function

```
void google::protobuf::internal::swap(ThreadSafeArenaStatsHandle & lhs,ThreadSafeArenaStatsHandle & rhs)
```

Передаёт управление std::swap с аргументами lhs.info_, rhs.info_. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает std::swap(lhs.info_, rhs.info_)
```

<a id="sym-291316"></a>

## google::protobuf::internal::Sample

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 143 · function

```
ThreadSafeArenaStatsHandle google::protobuf::internal::Sample()
```

AST · строки 143–148

```
144 Если (PROTOBUF_PREDICT_TRUE(--global_next_sample > 0))
145   Возвращает ThreadSafeArenaStatsHandle(nullptr)
147 Возвращает ThreadSafeArenaStatsHandle(SampleSlow(&global_next_sample))
```

<a id="sym-291317"></a>

## google::protobuf::internal::GlobalThreadSafeArenazSampler

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 188 · prototype

```
ThreadSafeArenazSampler & google::protobuf::internal::GlobalThreadSafeArenazSampler()
```

Комментарий исходника

```
Returns a global Sampler.
```

<a id="sym-291318"></a>

## google::protobuf::internal::SetThreadSafeArenazEnabled

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 191 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazEnabled(bool enabled)
```

Комментарий исходника

```
Enables or disables sampling for thread safe arenas.
```

<a id="sym-291319"></a>

## google::protobuf::internal::SetThreadSafeArenazSampleParameter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 194 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazSampleParameter(int32_t rate)
```

Комментарий исходника

```
Sets the rate at which thread safe arena will be sampled.
```

<a id="sym-291320"></a>

## google::protobuf::internal::SetThreadSafeArenazMaxSamples

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 197 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazMaxSamples(int32_t max)
```

Комментарий исходника

```
Sets a soft max for the number of samples that will be kept.
```

<a id="sym-291321"></a>

## google::protobuf::internal::SetThreadSafeArenazGlobalNextSample

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/arenaz_sampler.h, строка 200 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazGlobalNextSample(int64_t next_sample)
```

Комментарий исходника

```
Sets the current value for when arenas should be next sampled.
```

<a id="sym-291322"></a>

## google::protobuf::compiler::CodeGenerator::CodeGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 72 · function

```
google::protobuf::compiler::CodeGenerator::CodeGenerator()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-291323"></a>

## google::protobuf::compiler::CodeGenerator::~CodeGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 73 · prototype

```
google::protobuf::compiler::CodeGenerator::~CodeGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-291324"></a>

## google::protobuf::compiler::CodeGenerator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 86 · prototype

```
bool google::protobuf::compiler::CodeGenerator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-291325"></a>

## google::protobuf::compiler::CodeGenerator::GenerateAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 102 · prototype

```
bool google::protobuf::compiler::CodeGenerator::GenerateAll(const std::vector<const FileDescriptor * > & files,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Комментарий исходника

```
Generates code for all given proto files.

WARNING: The canonical code generator design produces one or two output
files per input .proto file, and we do not wish to encourage alternate
designs.

A parameter is given as passed on the command line, as in |Generate()|
above.

Returns true if successful.  Otherwise, sets *error to a description of
the problem (e.g. "invalid parameter") and returns false.
```

<a id="sym-291326"></a>

## google::protobuf::compiler::CodeGenerator::GetSupportedFeatures

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 116 · function

```
uint64_t google::protobuf::compiler::CodeGenerator::GetSupportedFeatures() const
```

AST · строки 116–116

```
116 Возвращает 0
```

<a id="sym-291327"></a>

## google::protobuf::compiler::CodeGenerator::HasGenerateAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 122 · function

```
bool google::protobuf::compiler::CodeGenerator::HasGenerateAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–122

```
122 Возвращает true
```

<a id="sym-291328"></a>

## google::protobuf::compiler::CodeGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 125 · prototype

```
google::protobuf::compiler::CodeGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CodeGenerator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291329"></a>

## google::protobuf::compiler::GeneratorContext::GeneratorContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 134 · function

```
google::protobuf::compiler::GeneratorContext::GeneratorContext()
```

AST · строки 134–135

```
134 Пустое тело функции.
```

<a id="sym-291330"></a>

## google::protobuf::compiler::GeneratorContext::~GeneratorContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 136 · prototype

```
google::protobuf::compiler::GeneratorContext::~GeneratorContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-291331"></a>

## google::protobuf::compiler::GeneratorContext::Open

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 148 · prototype

```
io::ZeroCopyOutputStream * google::protobuf::compiler::GeneratorContext::Open(const std::string & filename)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-291332"></a>

## google::protobuf::compiler::GeneratorContext::OpenForAppend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 151 · prototype

```
io::ZeroCopyOutputStream * google::protobuf::compiler::GeneratorContext::OpenForAppend(const std::string & filename)
```

Комментарий исходника

```
Similar to Open() but the output will be appended to the file if exists
```

<a id="sym-291333"></a>

## google::protobuf::compiler::GeneratorContext::OpenForInsert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 159 · prototype

```
io::ZeroCopyOutputStream * google::protobuf::compiler::GeneratorContext::OpenForInsert(const std::string & filename,const std::string & insertion_point)
```

Комментарий исходника

```
Creates a ZeroCopyOutputStream which will insert code into the given file
at the given insertion point.  See plugin.proto (plugin.pb.h) for more
information on insertion points.  The default implementation
assert-fails -- it exists only for backwards-compatibility.

WARNING:  This feature is currently EXPERIMENTAL and is subject to change.
```

<a id="sym-291334"></a>

## google::protobuf::compiler::GeneratorContext::OpenForInsertWithGeneratedCodeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 167 · prototype

```
io::ZeroCopyOutputStream * google::protobuf::compiler::GeneratorContext::OpenForInsertWithGeneratedCodeInfo(const std::string & filename,const std::string & insertion_point,const google::protobuf::GeneratedCodeInfo & info)
```

Комментарий исходника

```
Similar to OpenForInsert, but if `info` is non-empty, will open (or create)
filename.pb.meta and insert info at the appropriate place with the
necessary shifts. The default implementation ignores `info`.

WARNING:  This feature will be REMOVED in the near future.
```

<a id="sym-291335"></a>

## google::protobuf::compiler::GeneratorContext::ListParsedFiles

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 174 · prototype

```
void google::protobuf::compiler::GeneratorContext::ListParsedFiles(std::vector<const FileDescriptor * > * output)
```

Комментарий исходника

```
Returns a vector of FileDescriptors for all the files being compiled
in this run.  Useful for languages, such as Go, that treat files
differently when compiled as a set rather than individually.
```

<a id="sym-291336"></a>

## google::protobuf::compiler::GeneratorContext::GetCompilerVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 178 · prototype

```
void google::protobuf::compiler::GeneratorContext::GetCompilerVersion(Version * version) const
```

Комментарий исходника

```
Retrieves the version number of the protocol compiler associated with
this GeneratorContext.
```

<a id="sym-291337"></a>

## google::protobuf::compiler::GeneratorContext::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 182 · prototype

```
google::protobuf::compiler::GeneratorContext::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(GeneratorContext)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291338"></a>

## google::protobuf::compiler::ParseGeneratorParameter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 195 · prototype

```
PROTOC_EXPORT void google::protobuf::compiler::ParseGeneratorParameter(const std::string &,std::vector<std::pair<std::string,std::string>> *)
```

Комментарий исходника

```
Several code generators treat the parameter argument as holding a
list of options separated by commas.  This helper function parses
a set of comma-delimited name/value pairs: e.g.,
"foo=bar,baz,qux=corge"
parses to the pairs:
("foo", "bar"), ("baz", ""), ("qux", "corge")
```

<a id="sym-291339"></a>

## google::protobuf::compiler::StripProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/code_generator.h, строка 199 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::StripProto(const std::string & filename)
```

Комментарий исходника

```
Strips ".proto" or ".protodevel" from the end of a filename.
```

<a id="sym-291340"></a>

## google::protobuf::compiler::CommandLineInterface::CommandLineInterface

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 117 · prototype

```
google::protobuf::compiler::CommandLineInterface::CommandLineInterface()
```

Вхождение вызова · строки 117–117

```
117 В теле другой функции вызывается CommandLineInterface(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291341"></a>

## google::protobuf::compiler::CommandLineInterface::~CommandLineInterface

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 118 · prototype

```
google::protobuf::compiler::CommandLineInterface::~CommandLineInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-291342"></a>

## google::protobuf::compiler::CommandLineInterface::RegisterGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 136 · prototype

```
void google::protobuf::compiler::CommandLineInterface::RegisterGenerator(const std::string & flag_name,CodeGenerator * generator,const std::string & help_text)
```

Комментарий исходника

```
Register a code generator for a language.

Parameters:
* flag_name: The command-line flag used to specify an output file of
this type.  The name must start with a '-'.  If the name is longer
than one letter, it must start with two '-'s.
* generator: The CodeGenerator which will be called to generate files
of this type.
* help_text: Text describing this flag in the --help output.

Some generators accept extra parameters.  You can specify this parameter
on the command-line by placing it before the output directory, separated
by a colon:
protoc --foo_out=enable_bar:outdir
The text before the colon is passed to CodeGenerator::Generate() as the
"parameter".
```

<a id="sym-291343"></a>

## google::protobuf::compiler::CommandLineInterface::RegisterGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 147 · prototype

```
void google::protobuf::compiler::CommandLineInterface::RegisterGenerator(const std::string & flag_name,const std::string & option_flag_name,CodeGenerator * generator,const std::string & help_text)
```

Комментарий исходника

```
Register a code generator for a language.
Besides flag_name you can specify another option_flag_name that could be
used to pass extra parameters to the registered code generator.
Suppose you have registered a generator by calling:
command_line_interface.RegisterGenerator("--foo_out", "--foo_opt", ...)
Then you could invoke the compiler with a command like:
protoc --foo_out=enable_bar:outdir --foo_opt=enable_baz
This will pass "enable_bar,enable_baz" as the parameter to the generator.
```

<a id="sym-291344"></a>

## google::protobuf::compiler::CommandLineInterface::AllowPlugins

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 188 · prototype

```
void google::protobuf::compiler::CommandLineInterface::AllowPlugins(const std::string & exe_name_prefix)
```

Комментарий исходника

```
Enables "plugins".  In this mode, if a command-line flag ends with "_out"
but does not match any registered generator, the compiler will attempt to
find a "plugin" to implement the generator.  Plugins are just executables.
They should live somewhere in the PATH.

The compiler determines the executable name to search for by concatenating
exe_name_prefix with the unrecognized flag name, removing "_out".  So, for
example, if exe_name_prefix is "protoc-" and you pass the flag --foo_out,
the compiler will try to run the program "protoc-gen-foo".

The plugin program should implement the following usage:
plugin [--out=OUTDIR] [--parameter=PARAMETER] PROTO_FILES < DESCRIPTORS
--out indicates the output directory (as passed to the --foo_out
parameter); if omitted, the current directory should be used.  --parameter
gives the generator parameter, if any was provided (see below).  The
PROTO_FILES list the .proto files which were given on the compiler
command-line; these are the files for which the plugin is expected to
generate output code.  Finally, DESCRIPTORS is an encoded FileDescriptorSet
(as defined in descriptor.proto).  This is piped to the plugin's stdin.
The set will include descriptors for all the files listed in PROTO_FILES as
well as all files that they import.  The plugin MUST NOT attempt to read
the PROTO_FILES directly -- it must use the FileDescriptorSet.

The plugin should generate whatever files are necessary, as code generators
normally do.  It should write the names of all files it generates to
stdout.  The names should be relative to the output directory, NOT absolute
names or relative to the current directory.  If any errors occur, error
messages should be written to stderr.  If an error is fatal, the plugin
should exit with a non-zero exit code.

Plugins can have generator parameters similar to normal built-in
generators. Extra generator parameters can be passed in via a matching
"_opt" parameter. For example:
protoc --plug_out=enable_bar:outdir --plug_opt=enable_baz
This will pass "enable_bar,enable_baz" as the parameter to the plugin.
```

<a id="sym-291345"></a>

## google::protobuf::compiler::CommandLineInterface::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 195 · prototype

```
int google::protobuf::compiler::CommandLineInterface::Run(int argc,const char * const argv[])
```

Комментарий исходника

```
Run the Protocol Compiler with the given command-line parameters.
Returns the error code which should be returned by main().

It may not be safe to call Run() in a multi-threaded environment because
it calls strerror().  I'm not sure why you'd want to do this anyway.
```

<a id="sym-291346"></a>

## google::protobuf::compiler::CommandLineInterface::SetInputsAreProtoPathRelative

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 201 · function

```
void google::protobuf::compiler::CommandLineInterface::SetInputsAreProtoPathRelative(bool)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-291347"></a>

## google::protobuf::compiler::CommandLineInterface::SetVersionInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 206 · function

```
void google::protobuf::compiler::CommandLineInterface::SetVersionInfo(const std::string & text)
```

Выполняет присваивание version_info_ из text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–206

```
206 Записывает в version_info_ значение text
```

<a id="sym-291348"></a>

## google::protobuf::compiler::CommandLineInterface::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 219 · prototype

```
void google::protobuf::compiler::CommandLineInterface::Clear()
```

Комментарий исходника

```
Clear state from previous Run().
```

<a id="sym-291349"></a>

## google::protobuf::compiler::CommandLineInterface::MakeProtoProtoPathRelative

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 223 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::MakeProtoProtoPathRelative(DiskSourceTree * source_tree,std::string * proto,DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
Remaps the proto file so that it is relative to one of the directories
in proto_path_.  Returns false if an error occurred.
```

<a id="sym-291350"></a>

## google::protobuf::compiler::CommandLineInterface::MakeInputsBeProtoPathRelative

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 229 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::MakeInputsBeProtoPathRelative(DiskSourceTree * source_tree,DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
Remaps each file in input_files_ so that it is relative to one of the
directories in proto_path_.  Returns false if an error occurred.
```

<a id="sym-291351"></a>

## google::protobuf::compiler::CommandLineInterface::EnforceProto3OptionalSupport

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 234 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::EnforceProto3OptionalSupport(const std::string & codegen_name,uint64_t supported_features,const std::vector<const FileDescriptor * > & parsed_files) const
```

Комментарий исходника

```
Fails if these files use proto3 optional and the code generator doesn't
support it. This is a permanent check.
```

<a id="sym-291352"></a>

## google::protobuf::compiler::CommandLineInterface::ParseArguments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 247 · prototype

```
ParseArgumentStatus google::protobuf::compiler::CommandLineInterface::ParseArguments(int argc,const char * const argv[])
```

Комментарий исходника

```
Parse all command-line arguments.
```

<a id="sym-291353"></a>

## google::protobuf::compiler::CommandLineInterface::ExpandArgumentFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 251 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::ExpandArgumentFile(const std::string & file,std::vector<std::string> * arguments)
```

Комментарий исходника

```
Read an argument file and append the file's content to the list of
arguments. Return false if the file cannot be read.
```

<a id="sym-291354"></a>

## google::protobuf::compiler::CommandLineInterface::ParseArgument

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 265 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::ParseArgument(const char * arg,std::string * name,std::string * value)
```

Комментарий исходника

```
Parses a command-line argument into a name/value pair.  Returns
true if the next argument in the argv should be used as the value,
false otherwise.

Examples:
"-Isrc/protos" ->
name = "-I", value = "src/protos"
"--cpp_out=src/foo.pb2.cc" ->
name = "--cpp_out", value = "src/foo.pb2.cc"
"foo.proto" ->
name = "", value = "foo.proto"
```

<a id="sym-291355"></a>

## google::protobuf::compiler::CommandLineInterface::InterpretArgument

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 268 · prototype

```
ParseArgumentStatus google::protobuf::compiler::CommandLineInterface::InterpretArgument(const std::string & name,const std::string & value)
```

Комментарий исходника

```
Interprets arguments parsed with ParseArgument.
```

<a id="sym-291356"></a>

## google::protobuf::compiler::CommandLineInterface::PrintHelpText

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 272 · prototype

```
void google::protobuf::compiler::CommandLineInterface::PrintHelpText()
```

Комментарий исходника

```
Print the --help text to stderr.
```

<a id="sym-291357"></a>

## google::protobuf::compiler::CommandLineInterface::InitializeDiskSourceTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 275 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::InitializeDiskSourceTree(DiskSourceTree * source_tree,DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
Loads proto_path_ into the provided source_tree.
```

<a id="sym-291358"></a>

## google::protobuf::compiler::CommandLineInterface::VerifyInputFilesInDescriptors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 279 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::VerifyInputFilesInDescriptors(DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
Verify that all the input files exist in the given database.
```

<a id="sym-291359"></a>

## google::protobuf::compiler::CommandLineInterface::ParseInputFiles

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 282 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::ParseInputFiles(DescriptorPool * descriptor_pool,DiskSourceTree * source_tree,std::vector<const FileDescriptor * > * parsed_files)
```

Комментарий исходника

```
Parses input_files_ into parsed_files
```

<a id="sym-291360"></a>

## google::protobuf::compiler::CommandLineInterface::GenerateOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 288 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::GenerateOutput(const std::vector<const FileDescriptor * > & parsed_files,const OutputDirective & output_directive,GeneratorContext * generator_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-291361"></a>

## google::protobuf::compiler::CommandLineInterface::GeneratePluginOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 291 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::GeneratePluginOutput(const std::vector<const FileDescriptor * > & parsed_files,const std::string & plugin_name,const std::string & parameter,GeneratorContext * generator_context,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-291362"></a>

## google::protobuf::compiler::CommandLineInterface::EncodeOrDecode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 297 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::EncodeOrDecode(const DescriptorPool * pool)
```

Комментарий исходника

```
Implements --encode and --decode.
```

<a id="sym-291363"></a>

## google::protobuf::compiler::CommandLineInterface::WriteDescriptorSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 300 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::WriteDescriptorSet(const std::vector<const FileDescriptor * > & parsed_files)
```

Комментарий исходника

```
Implements the --descriptor_set_out option.
```

<a id="sym-291364"></a>

## google::protobuf::compiler::CommandLineInterface::GenerateDependencyManifestFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 304 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::GenerateDependencyManifestFile(const std::vector<const FileDescriptor * > & parsed_files,const GeneratorContextMap & output_directories,DiskSourceTree * source_tree)
```

Комментарий исходника

```
Implements the --dependency_out option
```

<a id="sym-291365"></a>

## google::protobuf::compiler::CommandLineInterface::GetTransitiveDependencies

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 318 · prototype

```
void google::protobuf::compiler::CommandLineInterface::GetTransitiveDependencies(const FileDescriptor * file,bool include_json_name,bool include_source_code_info,std::set<const FileDescriptor * > * already_seen,RepeatedPtrField<FileDescriptorProto> * output)
```

Комментарий исходника

```
Get all transitive dependencies of the given file (including the file
itself), adding them to the given list of FileDescriptorProtos.  The
protos will be ordered such that every file is listed before any file that
depends on it, so that you can call DescriptorPool::BuildFile() on them
in order.  Any files in *already_seen will not be added, and each file
added will be inserted into *already_seen.  If include_source_code_info is
true then include the source code information in the FileDescriptorProtos.
If include_json_name is true, populate the json_name field of
FieldDescriptorProto for all fields.
```

<a id="sym-291366"></a>

## google::protobuf::compiler::CommandLineInterface::PrintFreeFieldNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 338 · prototype

```
void google::protobuf::compiler::CommandLineInterface::PrintFreeFieldNumbers(const Descriptor * descriptor)
```

Комментарий исходника

```
Implements the --print_free_field_numbers. This function prints free field
numbers into stdout for the message and it's nested message types in
post-order, i.e. nested types first. Printed range are left-right
inclusive, i.e. [a, b].

Groups:
For historical reasons, groups are considered to share the same
field number space with the parent message, thus it will not print free
field numbers for groups. The field numbers used in the groups are
excluded in the free field numbers of the parent message.

Extension Ranges:
Extension ranges are considered ocuppied field numbers and they will not be
listed as free numbers in the output.
```

<a id="sym-291367"></a>

## google::protobuf::compiler::CommandLineInterface::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/command_line_interface.h, строка 455 · prototype

```
google::protobuf::compiler::CommandLineInterface::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CommandLineInterface)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291368"></a>

## google::protobuf::compiler::cpp::FileGenerator::FileGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 72 · prototype

```
google::protobuf::compiler::cpp::FileGenerator::FileGenerator(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
See generator.cc for the meaning of dllexport_decl.
```

<a id="sym-291369"></a>

## google::protobuf::compiler::cpp::FileGenerator::~FileGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 73 · prototype

```
google::protobuf::compiler::cpp::FileGenerator::~FileGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-291370"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateHeader

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 76 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateHeader(io::Printer * printer)
```

Комментарий исходника

```
Shared code between the two header generators below.
```

<a id="sym-291371"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateProtoHeader

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 80 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateProtoHeader(io::Printer * printer,const std::string & info_path)
```

Комментарий исходника

```
info_path, if non-empty, should be the path (relative to printer's
output) to the metadata file describing this proto header.
```

<a id="sym-291372"></a>

## google::protobuf::compiler::cpp::FileGenerator::GeneratePBHeader

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 83 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GeneratePBHeader(io::Printer * printer,const std::string & info_path)
```

Комментарий исходника

```
info_path, if non-empty, should be the path (relative to printer's
output) to the metadata file describing this PB header.
```

<a id="sym-291373"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateSource

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 84 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateSource(io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291374"></a>

## google::protobuf::compiler::cpp::FileGenerator::NumMessages

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 92 · function

```
int google::protobuf::compiler::cpp::FileGenerator::NumMessages() const
```

Возвращает результат message_generators_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает message_generators_.size()
```

<a id="sym-291375"></a>

## google::protobuf::compiler::cpp::FileGenerator::NumExtensions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 93 · function

```
int google::protobuf::compiler::cpp::FileGenerator::NumExtensions() const
```

Возвращает результат extension_generators_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает extension_generators_.size()
```

<a id="sym-291376"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateSourceForMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 95 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateSourceForMessage(int idx,io::Printer * printer)
```

Комментарий исходника

```
Generates the source file for one message.
```

<a id="sym-291377"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateSourceForExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 97 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateSourceForExtension(int idx,io::Printer * printer)
```

Комментарий исходника

```
Generates the source file for one extension.
```

<a id="sym-291378"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateGlobalSource

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 100 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateGlobalSource(io::Printer * printer)
```

Комментарий исходника

```
Generates a source file containing everything except messages and
extensions.
```

<a id="sym-291379"></a>

## google::protobuf::compiler::cpp::FileGenerator::IncludeFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 107 · function

```
void google::protobuf::compiler::cpp::FileGenerator::IncludeFile(const std::string & google3_name,io::Printer * printer)
```

Передаёт управление DoIncludeFile с аргументами google3_name, false, printer. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает DoIncludeFile(google3_name, false, printer)
```

<a id="sym-291380"></a>

## google::protobuf::compiler::cpp::FileGenerator::IncludeFileAndExport

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 110 · function

```
void google::protobuf::compiler::cpp::FileGenerator::IncludeFileAndExport(const std::string & google3_name,io::Printer * printer)
```

Передаёт управление DoIncludeFile с аргументами google3_name, true, printer. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает DoIncludeFile(google3_name, true, printer)
```

<a id="sym-291381"></a>

## google::protobuf::compiler::cpp::FileGenerator::DoIncludeFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 114 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::DoIncludeFile(const std::string & google3_name,bool do_export,io::Printer * printer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 108](symbols-0292.md#sym-291379) · [строка 112](symbols-0292.md#sym-291380)

<a id="sym-291382"></a>

## google::protobuf::compiler::cpp::FileGenerator::CreateHeaderInclude

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 117 · prototype

```
std::string google::protobuf::compiler::cpp::FileGenerator::CreateHeaderInclude(const std::string & basename,const FileDescriptor * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291383"></a>

## google::protobuf::compiler::cpp::FileGenerator::GetCrossFileReferencesForField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 119 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GetCrossFileReferencesForField(const FieldDescriptor * field,CrossFileReferences * refs)
```

Реализация для этой записи пока не установлена.

<a id="sym-291384"></a>

## google::protobuf::compiler::cpp::FileGenerator::GetCrossFileReferencesForFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 121 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GetCrossFileReferencesForFile(const FileDescriptor * file,CrossFileReferences * refs)
```

Реализация для этой записи пока не установлена.

<a id="sym-291385"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateInternalForwardDeclarations

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 123 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateInternalForwardDeclarations(const CrossFileReferences & refs,io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291386"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateSourceIncludes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 125 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateSourceIncludes(io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291387"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateSourcePrelude

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 126 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateSourcePrelude(io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291388"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateSourceDefaultInstance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 127 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateSourceDefaultInstance(int idx,io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291389"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateInitForSCC

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 129 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateInitForSCC(const SCC * scc,const CrossFileReferences & refs,io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291390"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateReflectionInitializationCode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 131 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateReflectionInitializationCode(io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291391"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateForwardDeclarations

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 134 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateForwardDeclarations(io::Printer * printer)
```

Комментарий исходника

```
For other imports, generates their forward-declarations.
```

<a id="sym-291392"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateTopHeaderGuard

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 137 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateTopHeaderGuard(io::Printer * printer,bool pb_h)
```

Комментарий исходника

```
Generates top or bottom of a header file.
```

<a id="sym-291393"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateBottomHeaderGuard

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 138 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateBottomHeaderGuard(io::Printer * printer,bool pb_h)
```

Реализация для этой записи пока не установлена.

<a id="sym-291394"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateLibraryIncludes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 141 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateLibraryIncludes(io::Printer * printer)
```

Комментарий исходника

```
Generates #include directives.
```

<a id="sym-291395"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateDependencyIncludes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 142 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateDependencyIncludes(io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291396"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateMetadataPragma

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 146 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateMetadataPragma(io::Printer * printer,const std::string & info_path)
```

Комментарий исходника

```
Generate a pragma to pull in metadata using the given info_path (if
non-empty). info_path should be relative to printer's output.
```

<a id="sym-291397"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateGlobalStateFunctionDeclarations

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 150 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateGlobalStateFunctionDeclarations(io::Printer * printer)
```

Комментарий исходника

```
Generates a couple of different pieces before definitions:
```

<a id="sym-291398"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateMessageDefinitions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 153 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateMessageDefinitions(io::Printer * printer)
```

Комментарий исходника

```
Generates types for classes.
```

<a id="sym-291399"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateEnumDefinitions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 155 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateEnumDefinitions(io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291400"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateServiceDefinitions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 158 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateServiceDefinitions(io::Printer * printer)
```

Комментарий исходника

```
Generates generic service definitions.
```

<a id="sym-291401"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateExtensionIdentifiers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 161 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateExtensionIdentifiers(io::Printer * printer)
```

Комментарий исходника

```
Generates extension identifiers.
```

<a id="sym-291402"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateInlineFunctionDefinitions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 164 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateInlineFunctionDefinitions(io::Printer * printer)
```

Комментарий исходника

```
Generates inline function definitions.
```

<a id="sym-291403"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateProto2NamespaceEnumSpecializations

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 166 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateProto2NamespaceEnumSpecializations(io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291404"></a>

## google::protobuf::compiler::cpp::FileGenerator::GenerateMacroUndefs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 175 · prototype

```
void google::protobuf::compiler::cpp::FileGenerator::GenerateMacroUndefs(io::Printer * printer)
```

Комментарий исходника

```
Sometimes the names we use in a .proto file happen to be defined as
macros on some platforms (e.g., macro/minor used in plugin.proto are
defined as macros in sys/types.h on FreeBSD and a few other platforms).
To make the generated code compile on these platforms, we either have to
undef the macro for these few platforms, or rename the field name for all
platforms. Since these names are part of protobuf public API, renaming is
generally a breaking change so we prefer the #undef approach.
```

<a id="sym-291405"></a>

## google::protobuf::compiler::cpp::FileGenerator::IsDepWeak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 177 · function

```
bool google::protobuf::compiler::cpp::FileGenerator::IsDepWeak(const FileDescriptor * dep) const
```

AST · строки 177–183

```
178 Если (weak_deps_.count(dep) != 0)
179   Вызывает GOOGLE_CHECK(!options_.opensource_runtime)
180   Возвращает true
182 Возвращает false
```

<a id="sym-291406"></a>

## google::protobuf::compiler::cpp::FileGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_file.h, строка 201 · prototype

```
google::protobuf::compiler::cpp::FileGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(FileGenerator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291407"></a>

## google::protobuf::compiler::cpp::CppGenerator::CppGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_generator.h, строка 57 · prototype

```
google::protobuf::compiler::cpp::CppGenerator::CppGenerator()
```

Вхождение вызова · строки 57–57

```
57 В теле другой функции вызывается CppGenerator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291408"></a>

## google::protobuf::compiler::cpp::CppGenerator::set_opensource_runtime

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_generator.h, строка 70 · function

```
void google::protobuf::compiler::cpp::CppGenerator::set_opensource_runtime(bool opensource)
```

Выполняет присваивание opensource_runtime_ из opensource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–72

```
71 Записывает в opensource_runtime_ значение opensource
```

<a id="sym-291409"></a>

## google::protobuf::compiler::cpp::CppGenerator::set_runtime_include_base

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_generator.h, строка 79 · function

```
void google::protobuf::compiler::cpp::CppGenerator::set_runtime_include_base(const std::string & base)
```

Выполняет присваивание runtime_include_base_ из base. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–81

```
80 Записывает в runtime_include_base_ значение base
```

<a id="sym-291410"></a>

## google::protobuf::compiler::cpp::CppGenerator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_generator.h, строка 84 · prototype

```
bool google::protobuf::compiler::cpp::CppGenerator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Комментарий исходника

```
implements CodeGenerator ----------------------------------------
```

<a id="sym-291411"></a>

## google::protobuf::compiler::cpp::CppGenerator::GetSupportedFeatures

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_generator.h, строка 88 · function

```
uint64_t google::protobuf::compiler::cpp::CppGenerator::GetSupportedFeatures() const
```

AST · строки 88–92

```
91 Возвращает FEATURE_PROTO3_OPTIONAL
```

<a id="sym-291412"></a>

## google::protobuf::compiler::cpp::CppGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_generator.h, строка 97 · prototype

```
google::protobuf::compiler::cpp::CppGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CppGenerator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291413"></a>

## google::protobuf::compiler::cpp::ProtobufNamespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 64 · function

```
std::string google::protobuf::compiler::cpp::ProtobufNamespace(const Options &)
```

AST · строки 64–66

```
65 Возвращает "PROTOBUF_NAMESPACE_ID"
```

<a id="sym-291414"></a>

## google::protobuf::compiler::cpp::MacroPrefix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 68 · function

```
std::string google::protobuf::compiler::cpp::MacroPrefix(const Options &)
```

AST · строки 68–70

```
69 Возвращает "GOOGLE_PROTOBUF"
```

<a id="sym-291415"></a>

## google::protobuf::compiler::cpp::DeprecatedAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 72 · function

```
std::string google::protobuf::compiler::cpp::DeprecatedAttribute(const Options &,const FieldDescriptor * d)
```

AST · строки 72–75

```
74 Возвращает d->options().deprecated() ? "PROTOBUF_DEPRECATED " : ""
```

<a id="sym-291416"></a>

## google::protobuf::compiler::cpp::DeprecatedAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 77 · function

```
std::string google::protobuf::compiler::cpp::DeprecatedAttribute(const Options &,const EnumValueDescriptor * d)
```

AST · строки 77–80

```
79 Возвращает d->options().deprecated() ? "PROTOBUF_DEPRECATED_ENUM " : ""
```

<a id="sym-291417"></a>

## google::protobuf::compiler::cpp::SetCommonVars

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 87 · prototype

```
void google::protobuf::compiler::cpp::SetCommonVars(const Options & options,std::map<std::string,std::string> * variables)
```

Реализация для этой записи пока не установлена.

<a id="sym-291418"></a>

## google::protobuf::compiler::cpp::SetCommonMessageDataVariables

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 91 · prototype

```
void google::protobuf::compiler::cpp::SetCommonMessageDataVariables(std::map<std::string,std::string> * variables)
```

Комментарий исходника

```
Variables to access message data from the message scope.
```

<a id="sym-291419"></a>

## google::protobuf::compiler::cpp::SetUnknownFieldsVariable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 94 · prototype

```
void google::protobuf::compiler::cpp::SetUnknownFieldsVariable(const Descriptor * descriptor,const Options & options,std::map<std::string,std::string> * variables)
```

Реализация для этой записи пока не установлена.

<a id="sym-291420"></a>

## google::protobuf::compiler::cpp::GetBootstrapBasename

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 98 · prototype

```
bool google::protobuf::compiler::cpp::GetBootstrapBasename(const Options & options,const std::string & basename,std::string * bootstrap_basename)
```

Реализация для этой записи пока не установлена.

<a id="sym-291421"></a>

## google::protobuf::compiler::cpp::MaybeBootstrap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 100 · prototype

```
bool google::protobuf::compiler::cpp::MaybeBootstrap(const Options & options,GeneratorContext * generator_context,bool bootstrap_flag,std::string * basename)
```

Реализация для этой записи пока не установлена.

<a id="sym-291422"></a>

## google::protobuf::compiler::cpp::IsBootstrapProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 102 · prototype

```
bool google::protobuf::compiler::cpp::IsBootstrapProto(const Options & options,const FileDescriptor * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291423"></a>

## google::protobuf::compiler::cpp::Namespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 108 · prototype

```
std::string google::protobuf::compiler::cpp::Namespace(const FileDescriptor * d,const Options & options)
```

Комментарий исходника

```
Name space of the proto file. This namespace is such that the string
"<namespace>::some_name" is the correct fully qualified namespace.
This means if the package is empty the namespace is "", and otherwise
the namespace is "::foo::bar::...::baz" without trailing semi-colons.
```

<a id="sym-291424"></a>

## google::protobuf::compiler::cpp::Namespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 109 · prototype

```
std::string google::protobuf::compiler::cpp::Namespace(const Descriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291425"></a>

## google::protobuf::compiler::cpp::Namespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 110 · prototype

```
std::string google::protobuf::compiler::cpp::Namespace(const FieldDescriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291426"></a>

## google::protobuf::compiler::cpp::Namespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 111 · prototype

```
std::string google::protobuf::compiler::cpp::Namespace(const EnumDescriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291427"></a>

## google::protobuf::compiler::cpp::CanInitializeByZeroing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 114 · prototype

```
bool google::protobuf::compiler::cpp::CanInitializeByZeroing(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true if it's safe to reset "field" to zero.
```

<a id="sym-291428"></a>

## google::protobuf::compiler::cpp::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 116 · prototype

```
std::string google::protobuf::compiler::cpp::ClassName(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291429"></a>

## google::protobuf::compiler::cpp::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 117 · prototype

```
std::string google::protobuf::compiler::cpp::ClassName(const EnumDescriptor * enum_descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291430"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 119 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedClassName(const Descriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291431"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 120 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedClassName(const EnumDescriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291432"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 122 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedClassName(const Descriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-291433"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 123 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedClassName(const EnumDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-291434"></a>

## google::protobuf::compiler::cpp::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 135 · function

```
std::string google::protobuf::compiler::cpp::ClassName(const Descriptor * descriptor,bool qualified)
```

AST · строки 135–138

```
136 Возвращает qualified ? QualifiedClassName(descriptor, Options()) : ClassName(descriptor)
```

<a id="sym-291435"></a>

## google::protobuf::compiler::cpp::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 140 · function

```
std::string google::protobuf::compiler::cpp::ClassName(const EnumDescriptor * descriptor,bool qualified)
```

AST · строки 140–143

```
141 Возвращает qualified ? QualifiedClassName(descriptor, Options()) : ClassName(descriptor)
```

<a id="sym-291436"></a>

## google::protobuf::compiler::cpp::ExtensionName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 147 · prototype

```
std::string google::protobuf::compiler::cpp::ExtensionName(const FieldDescriptor * d)
```

Комментарий исходника

```
Returns the extension name prefixed with the class name if nested but without
the package name.
```

<a id="sym-291437"></a>

## google::protobuf::compiler::cpp::QualifiedExtensionName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 149 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedExtensionName(const FieldDescriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291438"></a>

## google::protobuf::compiler::cpp::QualifiedExtensionName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 151 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedExtensionName(const FieldDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-291439"></a>

## google::protobuf::compiler::cpp::DefaultInstanceType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 154 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultInstanceType(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Type name of default instance.
```

<a id="sym-291440"></a>

## google::protobuf::compiler::cpp::DefaultInstanceName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 158 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultInstanceName(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Non-qualified name of the default_instance of this message.
```

<a id="sym-291441"></a>

## google::protobuf::compiler::cpp::DefaultInstancePtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 163 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultInstancePtr(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Non-qualified name of the default instance pointer. This is used only for
implicit weak fields, where we need an extra indirection.
```

<a id="sym-291442"></a>

## google::protobuf::compiler::cpp::QualifiedDefaultInstanceName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 167 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedDefaultInstanceName(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Fully qualified name of the default_instance of this message.
```

<a id="sym-291443"></a>

## google::protobuf::compiler::cpp::QualifiedDefaultInstancePtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 171 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedDefaultInstancePtr(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Fully qualified name of the default instance pointer.
```

<a id="sym-291444"></a>

## google::protobuf::compiler::cpp::DescriptorTableName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 175 · prototype

```
std::string google::protobuf::compiler::cpp::DescriptorTableName(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
DescriptorTable variable name.
```

<a id="sym-291445"></a>

## google::protobuf::compiler::cpp::FileDllExport

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 180 · prototype

```
std::string google::protobuf::compiler::cpp::FileDllExport(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
When declaring symbol externs from another file, this macro will supply the
dllexport needed for the target file, if any.
```

<a id="sym-291446"></a>

## google::protobuf::compiler::cpp::SuperClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 183 · prototype

```
std::string google::protobuf::compiler::cpp::SuperClassName(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Name of the base class: google::protobuf::Message or google::protobuf::MessageLite.
```

<a id="sym-291447"></a>

## google::protobuf::compiler::cpp::ResolveKeyword

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 187 · prototype

```
std::string google::protobuf::compiler::cpp::ResolveKeyword(const std::string & name)
```

Комментарий исходника

```
Adds an underscore if necessary to prevent conflicting with a keyword.
```

<a id="sym-291448"></a>

## google::protobuf::compiler::cpp::FieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 193 · prototype

```
std::string google::protobuf::compiler::cpp::FieldName(const FieldDescriptor * field)
```

Комментарий исходника

```
Get the (unqualified) name that should be used for this field in C++ code.
The name is coerced to lower-case to emulate proto1 behavior.  People
should be using lowercase-with-underscores style for proto field names
anyway, so normally this just returns field->name().
```

<a id="sym-291449"></a>

## google::protobuf::compiler::cpp::FieldMemberName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 196 · prototype

```
std::string google::protobuf::compiler::cpp::FieldMemberName(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns the (unqualified) private member name for this field in C++ code.
```

<a id="sym-291450"></a>

## google::protobuf::compiler::cpp::EstimateAlignmentSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 202 · prototype

```
int google::protobuf::compiler::cpp::EstimateAlignmentSize(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns an estimate of the compiler's alignment for the field.  This
can't guarantee to be correct because the generated code could be compiled on
different systems with different alignment rules.  The estimates below assume
64-bit pointers.
```

<a id="sym-291451"></a>

## google::protobuf::compiler::cpp::FieldConstantName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 206 · prototype

```
std::string google::protobuf::compiler::cpp::FieldConstantName(const FieldDescriptor * field)
```

Комментарий исходника

```
Get the unqualified name that should be used for a field's field
number constant.
```

<a id="sym-291452"></a>

## google::protobuf::compiler::cpp::FieldScope

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 210 · function

```
const Descriptor * google::protobuf::compiler::cpp::FieldScope(const FieldDescriptor * field)
```

AST · строки 210–213

```
211 Возвращает field->is_extension() ? field->extension_scope() : field->containing_type()
```

<a id="sym-291453"></a>

## google::protobuf::compiler::cpp::FieldMessageTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 217 · prototype

```
std::string google::protobuf::compiler::cpp::FieldMessageTypeName(const FieldDescriptor * field,const Options & options)
```

Комментарий исходника

```
Returns the fully-qualified type name field->message_type().  Usually this
is just ClassName(field->message_type(), true);
```

<a id="sym-291454"></a>

## google::protobuf::compiler::cpp::PrimitiveTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 221 · prototype

```
const char * google::protobuf::compiler::cpp::PrimitiveTypeName(FieldDescriptor::CppType type)
```

Комментарий исходника

```
Get the C++ type name for a primitive type (e.g. "double", "::google::protobuf::int32", etc.).
```

<a id="sym-291455"></a>

## google::protobuf::compiler::cpp::PrimitiveTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 222 · prototype

```
std::string google::protobuf::compiler::cpp::PrimitiveTypeName(const Options & options,FieldDescriptor::CppType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-291456"></a>

## google::protobuf::compiler::cpp::DeclaredTypeMethodName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 227 · prototype

```
const char * google::protobuf::compiler::cpp::DeclaredTypeMethodName(FieldDescriptor::Type type)
```

Комментарий исходника

```
Get the declared type name in CamelCase format, as is used e.g. for the
methods of WireFormat.  For example, TYPE_INT32 becomes "Int32".
```

<a id="sym-291457"></a>

## google::protobuf::compiler::cpp::Int32ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 230 · prototype

```
std::string google::protobuf::compiler::cpp::Int32ToString(int number)
```

Комментарий исходника

```
Return the code that evaluates to the number when compiled.
```

<a id="sym-291458"></a>

## google::protobuf::compiler::cpp::DefaultValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 233 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultValue(const Options & options,const FieldDescriptor * field)
```

Комментарий исходника

```
Get code that evaluates to the field's default value.
```

<a id="sym-291459"></a>

## google::protobuf::compiler::cpp::DefaultValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 236 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultValue(const FieldDescriptor * field)
```

Комментарий исходника

```
Compatibility function for callers outside proto2.
```

<a id="sym-291460"></a>

## google::protobuf::compiler::cpp::FilenameIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 239 · prototype

```
std::string google::protobuf::compiler::cpp::FilenameIdentifier(const std::string & filename)
```

Комментарий исходника

```
Convert a file name into a valid identifier.
```

<a id="sym-291461"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 243 · prototype

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const std::string & filename,const Options & options)
```

Комментарий исходника

```
For each .proto file generates a unique name. To prevent collisions of
symbols in the global namespace
```

<a id="sym-291462"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 245 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const FileDescriptor * d,const Options & options)
```

AST · строки 245–248

```
247 Возвращает UniqueName(name, d->name(), options)
```

<a id="sym-291463"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 249 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const Descriptor * d,const Options & options)
```

AST · строки 249–252

```
251 Возвращает UniqueName(name, d->file(), options)
```

<a id="sym-291464"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 253 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const EnumDescriptor * d,const Options & options)
```

AST · строки 253–256

```
255 Возвращает UniqueName(name, d->file(), options)
```

<a id="sym-291465"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 257 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const ServiceDescriptor * d,const Options & options)
```

AST · строки 257–261

```
260 Возвращает UniqueName(name, d->file(), options)
```

<a id="sym-291466"></a>

## google::protobuf::compiler::cpp::InternalRuntimeOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 265 · function

```
Options google::protobuf::compiler::cpp::InternalRuntimeOptions()
```

AST · строки 265–269

```
266 Объявляет — Options options;
267 Записывает в options.opensource_runtime значение false
268 Возвращает options
```

<a id="sym-291467"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 270 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const std::string & filename)
```

AST · строки 270–273

```
272 Возвращает UniqueName(name, filename, InternalRuntimeOptions())
```

<a id="sym-291468"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 274 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const FileDescriptor * d)
```

AST · строки 274–277

```
276 Возвращает UniqueName(name, d->name(), InternalRuntimeOptions())
```

<a id="sym-291469"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 278 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const Descriptor * d)
```

AST · строки 278–280

```
279 Возвращает UniqueName(name, d->file(), InternalRuntimeOptions())
```

<a id="sym-291470"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 281 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const EnumDescriptor * d)
```

AST · строки 281–284

```
283 Возвращает UniqueName(name, d->file(), InternalRuntimeOptions())
```

<a id="sym-291471"></a>

## google::protobuf::compiler::cpp::UniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 285 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(const std::string & name,const ServiceDescriptor * d)
```

AST · строки 285–288

```
287 Возвращает UniqueName(name, d->file(), InternalRuntimeOptions())
```

<a id="sym-291472"></a>

## google::protobuf::compiler::cpp::QualifiedFileLevelSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 291 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedFileLevelSymbol(const FileDescriptor * file,const std::string & name,const Options & options)
```

Комментарий исходника

```
Return the qualified C++ name for a file level symbol.
```

<a id="sym-291473"></a>

## google::protobuf::compiler::cpp::EscapeTrigraphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 296 · prototype

```
std::string google::protobuf::compiler::cpp::EscapeTrigraphs(const std::string & to_escape)
```

Комментарий исходника

```
Escape C++ trigraphs by escaping question marks to \?
```

<a id="sym-291474"></a>

## google::protobuf::compiler::cpp::SafeFunctionName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 299 · prototype

```
std::string google::protobuf::compiler::cpp::SafeFunctionName(const Descriptor * descriptor,const FieldDescriptor * field,const std::string & prefix)
```

Комментарий исходника

```
Escaped function name to eliminate naming conflict.
```

<a id="sym-291475"></a>

## google::protobuf::compiler::cpp::PublicUnknownFieldsAccessors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 304 · function

```
bool google::protobuf::compiler::cpp::PublicUnknownFieldsAccessors(const Descriptor * message)
```

AST · строки 304–306

```
305 Возвращает message->file()->syntax() != FileDescriptor::SYNTAX_PROTO3
```

<a id="sym-291476"></a>

## google::protobuf::compiler::cpp::GetOptimizeFor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 309 · prototype

```
FileOptions_OptimizeMode google::protobuf::compiler::cpp::GetOptimizeFor(const FileDescriptor * file,const Options & options)
```

[Разбор связанной реализации](symbols-0292.md#sym-291517)

Комментарий исходника

```
Returns the optimize mode for <file>, respecting <options.enforce_lite>.
```

<a id="sym-291477"></a>

## google::protobuf::compiler::cpp::UseUnknownFieldSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 314 · function

```
bool google::protobuf::compiler::cpp::UseUnknownFieldSet(const FileDescriptor * file,const Options & options)
```

AST · строки 314–317

```
316 Возвращает GetOptimizeFor(file, options) != FileOptions::LITE_RUNTIME
```

<a id="sym-291478"></a>

## google::protobuf::compiler::cpp::IsWeak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 319 · function

```
bool google::protobuf::compiler::cpp::IsWeak(const FieldDescriptor * field,const Options & options)
```

AST · строки 319–325

```
320 Если (field->options().weak())
321   Вызывает GOOGLE_CHECK(!options.opensource_runtime)
322   Возвращает true
324 Возвращает false
```

<a id="sym-291479"></a>

## google::protobuf::compiler::cpp::IsStringInlined

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 327 · prototype

```
bool google::protobuf::compiler::cpp::IsStringInlined(const FieldDescriptor * descriptor,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291480"></a>

## google::protobuf::compiler::cpp::EffectiveStringCType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 331 · prototype

```
FieldOptions::CType google::protobuf::compiler::cpp::EffectiveStringCType(const FieldDescriptor * field,const Options & options)
```

Комментарий исходника

```
For a string field, returns the effective ctype.  If the actual ctype is
not supported, returns the default of STRING.
```

<a id="sym-291481"></a>

## google::protobuf::compiler::cpp::IsCord

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 334 · function

```
bool google::protobuf::compiler::cpp::IsCord(const FieldDescriptor * field,const Options & options)
```

AST · строки 334–337

```
335 Возвращает field->cpp_type() == FieldDescriptor::CPPTYPE_STRING && EffectiveStringCType(field, options) == FieldOptions::CORD
```

<a id="sym-291482"></a>

## google::protobuf::compiler::cpp::IsString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 339 · function

```
bool google::protobuf::compiler::cpp::IsString(const FieldDescriptor * field,const Options & options)
```

AST · строки 339–342

```
340 Возвращает field->cpp_type() == FieldDescriptor::CPPTYPE_STRING && EffectiveStringCType(field, options) == FieldOptions::STRING
```

<a id="sym-291483"></a>

## google::protobuf::compiler::cpp::IsStringPiece

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 344 · function

```
bool google::protobuf::compiler::cpp::IsStringPiece(const FieldDescriptor * field,const Options & options)
```

AST · строки 344–348

```
346 Возвращает field->cpp_type() == FieldDescriptor::CPPTYPE_STRING && EffectiveStringCType(field, options) == FieldOptions::STRING_PIECE
```

<a id="sym-291484"></a>

## google::protobuf::compiler::cpp::HasLazyFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 353 · prototype

```
bool google::protobuf::compiler::cpp::HasLazyFields(const FileDescriptor * file,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Комментарий исходника

```
Does the given FileDescriptor use lazy fields?
```

<a id="sym-291485"></a>

## google::protobuf::compiler::cpp::IsLazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 357 · prototype

```
bool google::protobuf::compiler::cpp::IsLazy(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Комментарий исходника

```
Is the given field a supported lazy field?
```

<a id="sym-291486"></a>

## google::protobuf::compiler::cpp::IsExplicitLazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 362 · function

```
bool google::protobuf::compiler::cpp::IsExplicitLazy(const FieldDescriptor * field)
```

AST · строки 362–364

```
363 Возвращает field->options().lazy() || field->options().unverified_lazy()
```

<a id="sym-291487"></a>

## google::protobuf::compiler::cpp::IsLazilyVerifiedLazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 366 · function

```
bool google::protobuf::compiler::cpp::IsLazilyVerifiedLazy(const FieldDescriptor * field,const Options & options)
```

AST · строки 366–373

```
369 Возвращает IsExplicitLazy(field) && !field->is_repeated() && field->type() == FieldDescriptor::TYPE_MESSAGE && GetOptimizeFor(field->file(), options) != FileOptions::LITE_RUNTIME && !options.opensource_runtime
```

<a id="sym-291488"></a>

## google::protobuf::compiler::cpp::IsEagerlyVerifiedLazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 375 · function

```
bool google::protobuf::compiler::cpp::IsEagerlyVerifiedLazy(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

AST · строки 375–380

```
379 Возвращает IsLazy(field, options, scc_analyzer) && !IsExplicitLazy(field)
```

<a id="sym-291489"></a>

## google::protobuf::compiler::cpp::IsFieldUsed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 382 · function

```
bool google::protobuf::compiler::cpp::IsFieldUsed(const FieldDescriptor *,const Options &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 382–385

```
384 Возвращает true
```

<a id="sym-291490"></a>

## google::protobuf::compiler::cpp::IsFieldStripped

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 388 · function

```
bool google::protobuf::compiler::cpp::IsFieldStripped(const FieldDescriptor *,const Options &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 388–391

```
390 Возвращает false
```

<a id="sym-291491"></a>

## google::protobuf::compiler::cpp::HasExtensionsOrExtendableMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 394 · prototype

```
bool google::protobuf::compiler::cpp::HasExtensionsOrExtendableMessage(const FileDescriptor * file)
```

Комментарий исходника

```
Does the file contain any definitions that need extension_set.h?
```

<a id="sym-291492"></a>

## google::protobuf::compiler::cpp::HasRepeatedFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 399 · prototype

```
bool google::protobuf::compiler::cpp::HasRepeatedFields(const FileDescriptor * file)
```

Комментарий исходника

```
Does the file have any repeated fields, necessitating the file to include
repeated_field.h? This does not include repeated extensions, since those are
all stored internally in an ExtensionSet, not a separate RepeatedField*.
```

<a id="sym-291493"></a>

## google::protobuf::compiler::cpp::HasStringPieceFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 403 · prototype

```
bool google::protobuf::compiler::cpp::HasStringPieceFields(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Does the file have any string/bytes fields with ctype=STRING_PIECE? This
does not include extensions, since ctype is ignored for extensions.
```

<a id="sym-291494"></a>

## google::protobuf::compiler::cpp::HasCordFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 407 · prototype

```
bool google::protobuf::compiler::cpp::HasCordFields(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Does the file have any string/bytes fields with ctype=CORD? This does not
include extensions, since ctype is ignored for extensions.
```

<a id="sym-291495"></a>

## google::protobuf::compiler::cpp::HasMapFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 411 · prototype

```
bool google::protobuf::compiler::cpp::HasMapFields(const FileDescriptor * file)
```

Комментарий исходника

```
Does the file have any map fields, necessitating the file to include
map_field_inl.h and map.h.
```

<a id="sym-291496"></a>

## google::protobuf::compiler::cpp::HasEnumDefinitions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 414 · prototype

```
bool google::protobuf::compiler::cpp::HasEnumDefinitions(const FileDescriptor * file)
```

Комментарий исходника

```
Does this file have any enum type definitions?
```

<a id="sym-291497"></a>

## google::protobuf::compiler::cpp::HasGeneratedMethods

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 418 · function

```
bool google::protobuf::compiler::cpp::HasGeneratedMethods(const FileDescriptor * file,const Options & options)
```

AST · строки 418–421

```
420 Возвращает GetOptimizeFor(file, options) != FileOptions::CODE_SIZE
```

<a id="sym-291498"></a>

## google::protobuf::compiler::cpp::HasDescriptorMethods

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 424 · function

```
bool google::protobuf::compiler::cpp::HasDescriptorMethods(const FileDescriptor * file,const Options & options)
```

AST · строки 424–427

```
426 Возвращает GetOptimizeFor(file, options) != FileOptions::LITE_RUNTIME
```

<a id="sym-291499"></a>

## google::protobuf::compiler::cpp::HasGenericServices

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 430 · function

```
bool google::protobuf::compiler::cpp::HasGenericServices(const FileDescriptor * file,const Options & options)
```

AST · строки 430–435

```
432 Возвращает file->service_count() > 0 && GetOptimizeFor(file, options) != FileOptions::LITE_RUNTIME && file->options().cc_generic_services()
```

<a id="sym-291500"></a>

## google::protobuf::compiler::cpp::IsProto2MessageSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 437 · function

```
bool google::protobuf::compiler::cpp::IsProto2MessageSet(const Descriptor * descriptor,const Options & options)
```

AST · строки 437–444

```
439 Возвращает !options.opensource_runtime && options.enforce_mode != EnforceOptimizeMode::kLiteRuntime && !options.lite_implicit_weak_fields && descriptor->options().message_set_wire_format() && descriptor->full_name() == "google.protobuf.bridge.MessageSet"
```

<a id="sym-291501"></a>

## google::protobuf::compiler::cpp::IsMapEntryMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 446 · function

```
bool google::protobuf::compiler::cpp::IsMapEntryMessage(const Descriptor * descriptor)
```

AST · строки 446–448

```
447 Возвращает descriptor->options().map_entry()
```

<a id="sym-291502"></a>

## google::protobuf::compiler::cpp::IsStringOrMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 451 · prototype

```
bool google::protobuf::compiler::cpp::IsStringOrMessage(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true if the field's CPPTYPE is string or message.
```

<a id="sym-291503"></a>

## google::protobuf::compiler::cpp::UnderscoresToCamelCase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 453 · prototype

```
std::string google::protobuf::compiler::cpp::UnderscoresToCamelCase(const std::string & input,bool cap_next_letter)
```

Реализация для этой записи пока не установлена.

<a id="sym-291504"></a>

## google::protobuf::compiler::cpp::IsProto3

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 456 · function

```
bool google::protobuf::compiler::cpp::IsProto3(const FileDescriptor * file)
```

AST · строки 456–458

```
457 Возвращает file->syntax() == FileDescriptor::SYNTAX_PROTO3
```

<a id="sym-291505"></a>

## google::protobuf::compiler::cpp::HasHasbit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 460 · function

```
bool google::protobuf::compiler::cpp::HasHasbit(const FieldDescriptor * field)
```

AST · строки 460–474

```
472 Возвращает (field->has_optional_keyword() || field->is_required()) && !field->options().weak()
```

<a id="sym-291506"></a>

## google::protobuf::compiler::cpp::HasPreservingUnknownEnumSemantics

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 478 · function

```
bool google::protobuf::compiler::cpp::HasPreservingUnknownEnumSemantics(const FieldDescriptor * field)
```

AST · строки 478–480

```
479 Возвращает field->file()->syntax() == FileDescriptor::SYNTAX_PROTO3
```

<a id="sym-291507"></a>

## google::protobuf::compiler::cpp::IsCrossFileMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 482 · function

```
bool google::protobuf::compiler::cpp::IsCrossFileMessage(const FieldDescriptor * field)
```

AST · строки 482–485

```
483 Возвращает field->type() == FieldDescriptor::TYPE_MESSAGE && field->message_type()->file() != field->file()
```

<a id="sym-291508"></a>

## google::protobuf::compiler::cpp::MakeDefaultName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 487 · function

```
std::string google::protobuf::compiler::cpp::MakeDefaultName(const FieldDescriptor * field)
```

AST · строки 487–490

```
488 Возвращает "_i_give_permission_to_break_this_code_default_" + FieldName(field) + "_"
```

<a id="sym-291509"></a>

## google::protobuf::compiler::cpp::MakeDefaultFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 502 · function

```
std::string google::protobuf::compiler::cpp::MakeDefaultFieldName(const FieldDescriptor * field)
```

Возвращает результат MakeDefaultName с аргументами field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–504

```
503 Возвращает MakeDefaultName(field)
```

<a id="sym-291510"></a>

## google::protobuf::compiler::cpp::MakeVarintCachedSizeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 506 · function

```
std::string google::protobuf::compiler::cpp::MakeVarintCachedSizeName(const FieldDescriptor * field)
```

AST · строки 506–508

```
507 Возвращает StrCat("_", FieldName(field), "_cached_byte_size_")
```

<a id="sym-291511"></a>

## google::protobuf::compiler::cpp::MakeVarintCachedSizeFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 521 · function

```
std::string google::protobuf::compiler::cpp::MakeVarintCachedSizeFieldName(const FieldDescriptor * field)
```

AST · строки 521–523

```
522 Возвращает StrCat("_", FieldName(field), "_cached_byte_size_")
```

<a id="sym-291512"></a>

## google::protobuf::compiler::cpp::IsAnyMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 529 · prototype

```
bool google::protobuf::compiler::cpp::IsAnyMessage(const FileDescriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Note: A lot of libraries detect Any protos based on Descriptor::full_name()
while the two functions below use FileDescriptor::name(). In a sane world the
two approaches should be equivalent. But if you are dealing with descriptors
from untrusted sources, you might need to match semantics across libraries.
```

<a id="sym-291513"></a>

## google::protobuf::compiler::cpp::IsAnyMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 530 · prototype

```
bool google::protobuf::compiler::cpp::IsAnyMessage(const Descriptor * descriptor,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291514"></a>

## google::protobuf::compiler::cpp::IsWellKnownMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 532 · prototype

```
bool google::protobuf::compiler::cpp::IsWellKnownMessage(const FileDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291515"></a>

## google::protobuf::compiler::cpp::IncludeGuard

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 534 · function

```
std::string google::protobuf::compiler::cpp::IncludeGuard(const FileDescriptor * file,bool pb_h,const Options & options)
```

AST · строки 534–556

```
538 Объявляет — std::string filename_identifier = FilenameIdentifier( file->name() + (pb_h && options.proto_h ? ".pb.h" : ""));
541 Если (IsWellKnownMessage(file))
546   Возвращает MacroPrefix(options) + "_INCLUDED_" + filename_identifier
547 Иначе
554   Возвращает "GOOGLE_PROTOBUF_INCLUDED_" + filename_identifier
```

<a id="sym-291516"></a>

## google::protobuf::compiler::cpp::GetOptimizeFor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 562 · prototype

```
FileOptions_OptimizeMode google::protobuf::compiler::cpp::GetOptimizeFor(const FileDescriptor * file,const Options & options,bool * has_opt_codesize_extension)
```

Комментарий исходника

```
Returns the OptimizeMode for this file, furthermore it updates a status
bool if has_opt_codesize_extension is non-null. If this status bool is true
it means this file contains an extension that itself is defined as
optimized_for = CODE_SIZE.
```

<a id="sym-291517"></a>

## google::protobuf::compiler::cpp::GetOptimizeFor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 565 · function

```
FileOptions_OptimizeMode google::protobuf::compiler::cpp::GetOptimizeFor(const FileDescriptor * file,const Options & options)
```

Возвращает результат GetOptimizeFor с аргументами file, options, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает GetOptimizeFor(file, options, nullptr)
```

<a id="sym-291518"></a>

## google::protobuf::compiler::cpp::NeedsEagerDescriptorAssignment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 569 · function

```
bool google::protobuf::compiler::cpp::NeedsEagerDescriptorAssignment(const FileDescriptor * file,const Options & options)
```

AST · строки 569–585

```
571 Объявляет — bool has_opt_codesize_extension;
572 Если (GetOptimizeFor(file, options, &has_opt_codesize_extension) == FileOptions::CODE_SIZE && has_opt_codesize_extension)
579   Возвращает true
580 Иначе
583   Возвращает false
```

<a id="sym-291519"></a>

## google::protobuf::compiler::cpp::FlattenMessagesInFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 588 · prototype

```
void google::protobuf::compiler::cpp::FlattenMessagesInFile(const FileDescriptor * file,std::vector<const Descriptor * > * result)
```

Комментарий исходника

```
This orders the messages in a .pb.cc as it's outputted by file.cc
```

<a id="sym-291520"></a>

## google::protobuf::compiler::cpp::FlattenMessagesInFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 590 · function

```
std::vector<const Descriptor * > google::protobuf::compiler::cpp::FlattenMessagesInFile(const FileDescriptor * file)
```

AST · строки 590–595

```
592 Объявляет — std::vector<const Descriptor*> result;
593 Вызывает FlattenMessagesInFile(file, &result)
594 Возвращает result
```

<a id="sym-291521"></a>

## google::protobuf::compiler::cpp::ForEachMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 598 · function

```
void google::protobuf::compiler::cpp::ForEachMessage(const Descriptor * descriptor,F && func)
```

AST · строки 598–602

```
599 Цикл — for (int i = 0; i < descriptor->nested_type_count(); i++)
600   Вызывает ForEachMessage(descriptor->nested_type(i), std::forward<F&&>(func))
601 Вызывает func(descriptor)
```

<a id="sym-291522"></a>

## google::protobuf::compiler::cpp::ForEachMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 605 · function

```
void google::protobuf::compiler::cpp::ForEachMessage(const FileDescriptor * descriptor,F && func)
```

AST · строки 605–608

```
606 Цикл — for (int i = 0; i < descriptor->message_type_count(); i++)
607   Вызывает ForEachMessage(descriptor->message_type(i), std::forward<F&&>(func))
```

<a id="sym-291523"></a>

## google::protobuf::compiler::cpp::HasWeakFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 610 · prototype

```
bool google::protobuf::compiler::cpp::HasWeakFields(const Descriptor * desc,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291524"></a>

## google::protobuf::compiler::cpp::HasWeakFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 611 · prototype

```
bool google::protobuf::compiler::cpp::HasWeakFields(const FileDescriptor * desc,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291525"></a>

## google::protobuf::compiler::cpp::ShouldIgnoreRequiredFieldCheck

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 615 · function

```
bool google::protobuf::compiler::cpp::ShouldIgnoreRequiredFieldCheck(const FieldDescriptor * field,const Options & options)
```

Возвращает результат IsLazilyVerifiedLazy с аргументами field, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–619

```
618 Возвращает IsLazilyVerifiedLazy(field, options)
```

<a id="sym-291526"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::MessageSCCAnalyzer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 635 · function

```
google::protobuf::compiler::cpp::MessageSCCAnalyzer::MessageSCCAnalyzer(const Options & options)
```

AST · строки 635–635

```
635 Инициализирует — : options_(options)
635 Пустое тело функции.
```

<a id="sym-291527"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::GetSCCAnalysis

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 637 · prototype

```
MessageAnalysis google::protobuf::compiler::cpp::MessageSCCAnalyzer::GetSCCAnalysis(const SCC * scc)
```

Реализация для этой записи пока не установлена.

<a id="sym-291528"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::HasRequiredFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 639 · function

```
bool google::protobuf::compiler::cpp::MessageSCCAnalyzer::HasRequiredFields(const Descriptor * descriptor)
```

AST · строки 639–642

```
640 Объявляет — MessageAnalysis result = GetSCCAnalysis(GetSCC(descriptor));
641 Возвращает result.contains_required || result.contains_extension
```

<a id="sym-291529"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::HasWeakField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 643 · function

```
bool google::protobuf::compiler::cpp::MessageSCCAnalyzer::HasWeakField(const Descriptor * descriptor)
```

AST · строки 643–646

```
644 Объявляет — MessageAnalysis result = GetSCCAnalysis(GetSCC(descriptor));
645 Возвращает result.contains_weak
```

<a id="sym-291530"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::GetSCC

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 647 · function

```
const SCC * google::protobuf::compiler::cpp::MessageSCCAnalyzer::GetSCC(const Descriptor * descriptor)
```

Возвращает результат analyzer_.GetSCC с аргументами descriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–649

```
648 Возвращает analyzer_.GetSCC(descriptor)
```

<a id="sym-291531"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::DepsGenerator::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 653 · function

```
std::vector<const Descriptor * > google::protobuf::compiler::cpp::MessageSCCAnalyzer::DepsGenerator::operator ()(const Descriptor * desc) const
```

AST · строки 653–661

```
654 Объявляет — std::vector<const Descriptor*> deps;
655 Цикл — for (int i = 0; i < desc->field_count(); i++)
656   Если (desc->field(i)->message_type())
657     Вызывает deps.push_back(desc->field(i)->message_type())
660 Возвращает deps
```

<a id="sym-291532"></a>

## google::protobuf::compiler::cpp::ListAllFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 668 · prototype

```
void google::protobuf::compiler::cpp::ListAllFields(const Descriptor * d,std::vector<const FieldDescriptor * > * fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-291533"></a>

## google::protobuf::compiler::cpp::ListAllFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 670 · prototype

```
void google::protobuf::compiler::cpp::ListAllFields(const FileDescriptor * d,std::vector<const FieldDescriptor * > * fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-291534"></a>

## google::protobuf::compiler::cpp::ForEachField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 674 · function

```
void google::protobuf::compiler::cpp::ForEachField(const Descriptor * d,T && func)
```

AST · строки 674–684

```
675 Цикл — for (int i = 0; i < d->nested_type_count(); i++)
676   Вызывает ForEachField(d->nested_type(i), std::forward<T&&>(func))
678 Цикл — for (int i = 0; i < d->extension_count(); i++)
679   Вызывает func(d->extension(i))
681 Цикл — for (int i = 0; i < d->field_count(); i++)
682   Вызывает func(d->field(i))
```

<a id="sym-291535"></a>

## google::protobuf::compiler::cpp::ForEachField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 687 · function

```
void google::protobuf::compiler::cpp::ForEachField(const FileDescriptor * d,T && func)
```

AST · строки 687–694

```
688 Цикл — for (int i = 0; i < d->message_type_count(); i++)
689   Вызывает ForEachField(d->message_type(i), std::forward<T&&>(func))
691 Цикл — for (int i = 0; i < d->extension_count(); i++)
692   Вызывает func(d->extension(i))
```

<a id="sym-291536"></a>

## google::protobuf::compiler::cpp::ListAllTypesForServices

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 696 · prototype

```
void google::protobuf::compiler::cpp::ListAllTypesForServices(const FileDescriptor * fd,std::vector<const Descriptor * > * types)
```

Реализация для этой записи пока не установлена.

<a id="sym-291537"></a>

## google::protobuf::compiler::cpp::UsingImplicitWeakFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 700 · prototype

```
bool google::protobuf::compiler::cpp::UsingImplicitWeakFields(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Indicates whether we should use implicit weak fields for this file.
```

<a id="sym-291538"></a>

## google::protobuf::compiler::cpp::IsImplicitWeakField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 704 · prototype

```
bool google::protobuf::compiler::cpp::IsImplicitWeakField(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Комментарий исходника

```
Indicates whether to treat this field as implicitly weak.
```

<a id="sym-291539"></a>

## google::protobuf::compiler::cpp::HasSimpleBaseClass

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 707 · function

```
bool google::protobuf::compiler::cpp::HasSimpleBaseClass(const Descriptor * desc,const Options & options)
```

AST · строки 707–714

```
708 Если (!HasDescriptorMethods(desc->file(), options))
708   Возвращает false
709 Если (desc->extension_range_count() != 0)
709   Возвращает false
710 Если (desc->field_count() == 0)
710   Возвращает true
713 Возвращает false
```

<a id="sym-291540"></a>

## google::protobuf::compiler::cpp::HasSimpleBaseClasses

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 716 · function

```
bool google::protobuf::compiler::cpp::HasSimpleBaseClasses(const FileDescriptor * file,const Options & options)
```

AST · строки 716–723

```
718 Объявляет — bool v = false;
719 Вызывает ForEachMessage(file, [&v, &options](const Descriptor* desc) { v |= HasSimpleBaseClass(desc, options); })
722 Возвращает v
```

<a id="sym-291541"></a>

## google::protobuf::compiler::cpp::HasSimpleBaseClasses::__anonee11cdcb0102

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 719 · function

```
google::protobuf::compiler::cpp::HasSimpleBaseClasses::__anonee11cdcb0102(const Descriptor* desc)
```

Лямбда AST · строки 719–721

```
719 Захват лямбды — [&v, &options]
720 Обновляет v операцией |= с HasSimpleBaseClass(desc, options)
```

<a id="sym-291542"></a>

## google::protobuf::compiler::cpp::SimpleBaseClass

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 725 · function

```
std::string google::protobuf::compiler::cpp::SimpleBaseClass(const Descriptor * desc,const Options & options)
```

AST · строки 725–735

```
727 Если (!HasDescriptorMethods(desc->file(), options))
727   Возвращает ""
728 Если (desc->extension_range_count() != 0)
728   Возвращает ""
729 Если (desc->field_count() == 0)
730   Возвращает "ZeroFieldsBase"
734 Возвращает ""
```

<a id="sym-291543"></a>

## google::protobuf::compiler::cpp::Formatter::Formatter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 777 · function

```
google::protobuf::compiler::cpp::Formatter::Formatter(io::Printer * printer)
```

AST · строки 777–777

```
777 Инициализирует — : printer_(printer)
777 Пустое тело функции.
```

<a id="sym-291544"></a>

## google::protobuf::compiler::cpp::Formatter::Formatter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 778 · function

```
google::protobuf::compiler::cpp::Formatter::Formatter(io::Printer * printer,const std::map<std::string,std::string> & vars)
```

AST · строки 778–780

```
780 Инициализирует — : printer_(printer), vars_(vars)
780 Пустое тело функции.
```

<a id="sym-291545"></a>

## google::protobuf::compiler::cpp::Formatter::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 783 · function

```
void google::protobuf::compiler::cpp::Formatter::Set(const std::string & key,const T & value)
```

AST · строки 783–785

```
784 Записывает в vars_[key] значение ToString(value)
```

<a id="sym-291546"></a>

## google::protobuf::compiler::cpp::Formatter::AddMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 787 · function

```
void google::protobuf::compiler::cpp::Formatter::AddMap(const std::map<std::string,std::string> & vars)
```

AST · строки 787–789

```
788 Перебор — for (const auto& keyval : vars)
788   Записывает в vars_[keyval.first] значение keyval.second
```

<a id="sym-291547"></a>

## google::protobuf::compiler::cpp::Formatter::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 792 · function

```
void google::protobuf::compiler::cpp::Formatter::operator ()(const char * format,const Args &...args) const
```

AST · строки 792–794

```
793 Вызывает printer_->FormatInternal({ToString(args)...}, vars_, format)
```

<a id="sym-291548"></a>

## google::protobuf::compiler::cpp::Formatter::Indent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 796 · function

```
void google::protobuf::compiler::cpp::Formatter::Indent() const
```

Передаёт управление printer_->Indent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 796–796

```
796 Вызывает printer_->Indent()
```

<a id="sym-291549"></a>

## google::protobuf::compiler::cpp::Formatter::Outdent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 797 · function

```
void google::protobuf::compiler::cpp::Formatter::Outdent() const
```

Передаёт управление printer_->Outdent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 797–797

```
797 Вызывает printer_->Outdent()
```

<a id="sym-291550"></a>

## google::protobuf::compiler::cpp::Formatter::printer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 798 · function

```
io::Printer * google::protobuf::compiler::cpp::Formatter::printer() const
```

AST · строки 798–798

```
798 Возвращает printer_
```

<a id="sym-291551"></a>

## google::protobuf::compiler::cpp::Formatter::ScopedIndenter::ScopedIndenter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 802 · function

```
google::protobuf::compiler::cpp::Formatter::ScopedIndenter::ScopedIndenter(Formatter * format)
```

AST · строки 802–804

```
802 Инициализирует — : format_(format)
803 Вызывает format_->Indent()
```

<a id="sym-291552"></a>

## google::protobuf::compiler::cpp::Formatter::ScopedIndenter::~ScopedIndenter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 805 · function

```
google::protobuf::compiler::cpp::Formatter::ScopedIndenter::~ScopedIndenter()
```

Передаёт управление format_->Outdent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 805–805

```
805 Вызывает format_->Outdent()
```

<a id="sym-291553"></a>

## google::protobuf::compiler::cpp::Formatter::ScopedIndent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 811 · function

```
PROTOBUF_NODISCARD ScopedIndenter google::protobuf::compiler::cpp::Formatter::ScopedIndent()
```

Возвращает результат ScopedIndenter с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–813

```
812 Возвращает ScopedIndenter(this)
```

<a id="sym-291554"></a>

## google::protobuf::compiler::cpp::Formatter::ScopedIndent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 815 · function

```
PROTOBUF_NODISCARD ScopedIndenter google::protobuf::compiler::cpp::Formatter::ScopedIndent(const char * format,const Args &&...args)
```

AST · строки 815–819

```
817 Вызывает (*this)(format, static_cast<Args&&>(args)...)
818 Возвращает ScopedIndenter(this)
```

<a id="sym-291555"></a>

## google::protobuf::compiler::cpp::Formatter::SaveState::SaveState

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 823 · function

```
google::protobuf::compiler::cpp::Formatter::SaveState::SaveState(Formatter * format)
```

AST · строки 823–824

```
824 Инициализирует — : format_(format), vars_(format->vars_)
824 Пустое тело функции.
```

<a id="sym-291556"></a>

## google::protobuf::compiler::cpp::Formatter::SaveState::~SaveState

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 825 · function

```
google::protobuf::compiler::cpp::Formatter::SaveState::~SaveState()
```

Передаёт управление format_->vars_.swap с аргументами vars_. Сам вызов записан как отдельная инструкция.

AST · строки 825–825

```
825 Вызывает format_->vars_.swap(vars_)
```

<a id="sym-291557"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 837 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const std::string & s)
```

AST · строки 837–837

```
837 Возвращает s
```

<a id="sym-291558"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 840 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(I x)
```

Возвращает результат StrCat с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–842

```
841 Возвращает StrCat(x)
```

<a id="sym-291559"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 843 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(strings::Hex x)
```

Возвращает результат StrCat с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–843

```
843 Возвращает StrCat(x)
```

<a id="sym-291560"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 844 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const FieldDescriptor * d)
```

Возвращает результат Payload с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–844

```
844 Возвращает Payload(d)
```

<a id="sym-291561"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 845 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const Descriptor * d)
```

Возвращает результат Payload с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 845–845

```
845 Возвращает Payload(d)
```

<a id="sym-291562"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 846 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const EnumDescriptor * d)
```

Возвращает результат Payload с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–846

```
846 Возвращает Payload(d)
```

<a id="sym-291563"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 847 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const EnumValueDescriptor * d)
```

Возвращает результат Payload с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–849

```
848 Возвращает Payload(d)
```

<a id="sym-291564"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 850 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const OneofDescriptor * d)
```

Возвращает результат Payload с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–850

```
850 Возвращает Payload(d)
```

<a id="sym-291565"></a>

## google::protobuf::compiler::cpp::Formatter::Payload

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 853 · function

```
std::string google::protobuf::compiler::cpp::Formatter::Payload(const Descriptor * descriptor)
```

AST · строки 853–862

```
854 Объявляет — std::vector<int> path;
855 Вызывает descriptor->GetLocationPath(&path)
856 Объявляет — GeneratedCodeInfo::Annotation annotation;
857 Перебор — for (int index : path)
858   Вызывает annotation.add_path(index)
860 Вызывает annotation.set_source_file(descriptor->file()->name())
861 Возвращает annotation.SerializeAsString()
```

<a id="sym-291566"></a>

## google::protobuf::compiler::cpp::PrintFieldComment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 866 · function

```
void google::protobuf::compiler::cpp::PrintFieldComment(const Formatter & format,const T * field)
```

AST · строки 866–875

```
870 Объявляет — DebugStringOptions options;
871 Записывает в options.elide_group_body значение true
872 Записывает в options.elide_oneof_body значение true
873 Объявляет — std::string def = field->DebugStringWithOptions(options);
874 Вызывает format("// $1$\n", def.substr(0, def.find_first_of('\n')))
```

<a id="sym-291567"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 879 · function

```
google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener(const Formatter & format)
```

AST · строки 879–880

```
880 Инициализирует — : printer_(format.printer())
880 Пустое тело функции.
```

<a id="sym-291568"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 881 · function

```
google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener(const std::string & name,const Formatter & format)
```

AST · строки 881–884

```
882 Инициализирует — : NamespaceOpener(format)
883 Вызывает ChangeTo(name)
```

<a id="sym-291569"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::~NamespaceOpener

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 885 · function

```
google::protobuf::compiler::cpp::NamespaceOpener::~NamespaceOpener()
```

Передаёт управление ChangeTo с аргументами "". Сам вызов записан как отдельная инструкция.

AST · строки 885–885

```
885 Вызывает ChangeTo("")
```

<a id="sym-291570"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::ChangeTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 887 · function

```
void google::protobuf::compiler::cpp::NamespaceOpener::ChangeTo(const std::string & name)
```

AST · строки 887–912

```
888 Объявляет — std::vector<std::string> new_stack_ = Split(name, "::", true);
890 Объявляет — size_t len = std::min(name_stack_.size(), new_stack_.size());
891 Объявляет — size_t common_idx = 0;
892 Цикл с условием — while (common_idx < len)
893   Если (name_stack_[common_idx] != new_stack_[common_idx])
893     Выходит из ближайшего цикла или switch — break;
894   Операция — common_idx++
896 Цикл — for (auto it = name_stack_.crbegin(); it != name_stack_.crend() - common_idx; ++it)
898   Если (*it == "PROTOBUF_NAMESPACE_ID")
899     Вызывает printer_->Print("PROTOBUF_NAMESPACE_CLOSE\n")
900   Иначе
901     Вызывает printer_->Print("}  // namespace $ns$\n", "ns", *it)
904 Вызывает name_stack_.swap(new_stack_)
905 Цикл — for (size_t i = common_idx; i < name_stack_.size(); ++i)
906   Если (name_stack_[i] == "PROTOBUF_NAMESPACE_ID")
907     Вызывает printer_->Print("PROTOBUF_NAMESPACE_OPEN\n")
908   Иначе
909     Вызывает printer_->Print("namespace $ns$ {\n", "ns", name_stack_[i])
```

<a id="sym-291571"></a>

## google::protobuf::compiler::cpp::GetUtf8CheckMode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 925 · prototype

```
Utf8CheckMode google::protobuf::compiler::cpp::GetUtf8CheckMode(const FieldDescriptor * field,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291572"></a>

## google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 928 · prototype

```
void google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForString(const FieldDescriptor * field,const Options & options,bool for_parse,const char * parameters,const Formatter & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-291573"></a>

## google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForCord

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 933 · prototype

```
void google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForCord(const FieldDescriptor * field,const Options & options,bool for_parse,const char * parameters,const Formatter & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-291574"></a>

## google::protobuf::compiler::cpp::FieldRangeImpl::Iterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 945 · function

```
value_type google::protobuf::compiler::cpp::FieldRangeImpl::Iterator::operator *()
```

Возвращает результат descriptor->field с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 945–945

```
945 Возвращает descriptor->field(idx)
```

<a id="sym-291575"></a>

## google::protobuf::compiler::cpp::FieldRangeImpl::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 947 · function

```
bool google::protobuf::compiler::cpp::FieldRangeImpl::operator ==(const Iterator & a,const Iterator & b)
```

AST · строки 947–950

```
948 Вызывает GOOGLE_DCHECK(a.descriptor == b.descriptor)
949 Возвращает a.idx == b.idx
```

<a id="sym-291576"></a>

## google::protobuf::compiler::cpp::FieldRangeImpl::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 951 · function

```
bool google::protobuf::compiler::cpp::FieldRangeImpl::operator !=(const Iterator & a,const Iterator & b)
```

AST · строки 951–953

```
952 Возвращает !(a == b)
```

<a id="sym-291577"></a>

## google::protobuf::compiler::cpp::FieldRangeImpl::Iterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 955 · function

```
Iterator & google::protobuf::compiler::cpp::FieldRangeImpl::Iterator::operator ++()
```

Границы Ctags · строки 955–958

```
956 Операция — idx++
957 Возвращает *this
```

<a id="sym-291578"></a>

## google::protobuf::compiler::cpp::FieldRangeImpl::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 964 · function

```
Iterator google::protobuf::compiler::cpp::FieldRangeImpl::begin() const
```

AST · строки 964–964

```
964 Возвращает {0, descriptor}
```

<a id="sym-291579"></a>

## google::protobuf::compiler::cpp::FieldRangeImpl::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 965 · function

```
Iterator google::protobuf::compiler::cpp::FieldRangeImpl::end() const
```

AST · строки 965–965

```
965 Возвращает {descriptor->field_count(), descriptor}
```

<a id="sym-291580"></a>

## google::protobuf::compiler::cpp::FieldRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 971 · function

```
FieldRangeImpl<T> google::protobuf::compiler::cpp::FieldRange(const T * desc)
```

AST · строки 971–973

```
972 Возвращает {desc}
```

<a id="sym-291581"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::Iterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 981 · function

```
value_type google::protobuf::compiler::cpp::OneOfRangeImpl::Iterator::operator *()
```

Возвращает результат descriptor->oneof_decl с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–981

```
981 Возвращает descriptor->oneof_decl(idx)
```

<a id="sym-291582"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 983 · function

```
bool google::protobuf::compiler::cpp::OneOfRangeImpl::operator ==(const Iterator & a,const Iterator & b)
```

AST · строки 983–986

```
984 Вызывает GOOGLE_DCHECK(a.descriptor == b.descriptor)
985 Возвращает a.idx == b.idx
```

<a id="sym-291583"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 987 · function

```
bool google::protobuf::compiler::cpp::OneOfRangeImpl::operator !=(const Iterator & a,const Iterator & b)
```

AST · строки 987–989

```
988 Возвращает !(a == b)
```

<a id="sym-291584"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::Iterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 991 · function

```
Iterator & google::protobuf::compiler::cpp::OneOfRangeImpl::Iterator::operator ++()
```

Границы Ctags · строки 991–994

```
992 Операция — idx++
993 Возвращает *this
```

<a id="sym-291585"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 1000 · function

```
Iterator google::protobuf::compiler::cpp::OneOfRangeImpl::begin() const
```

AST · строки 1000–1000

```
1000 Возвращает {0, descriptor}
```

<a id="sym-291586"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 1001 · function

```
Iterator google::protobuf::compiler::cpp::OneOfRangeImpl::end() const
```

AST · строки 1001–1003

```
1002 Возвращает {descriptor->real_oneof_decl_count(), descriptor}
```

<a id="sym-291587"></a>

## google::protobuf::compiler::cpp::OneOfRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 1008 · function

```
OneOfRangeImpl google::protobuf::compiler::cpp::OneOfRange(const Descriptor * desc)
```

AST · строки 1008–1008

```
1008 Возвращает {desc}
```

<a id="sym-291588"></a>

## google::protobuf::compiler::cpp::StripProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 1010 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::StripProto(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-291589"></a>

## google::protobuf::compiler::cpp::EnableMessageOwnedArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 1012 · prototype

```
bool google::protobuf::compiler::cpp::EnableMessageOwnedArena(const Descriptor * desc,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-291590"></a>

## google::protobuf::compiler::cpp::ShouldVerify

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 1014 · prototype

```
bool google::protobuf::compiler::cpp::ShouldVerify(const Descriptor * descriptor,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291591"></a>

## google::protobuf::compiler::cpp::ShouldVerify

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_helpers.h, строка 1016 · prototype

```
bool google::protobuf::compiler::cpp::ShouldVerify(const FileDescriptor * file,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-291592"></a>

## google::protobuf::compiler::cpp::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 57 · prototype

```
std::string google::protobuf::compiler::cpp::ClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
Returns the unqualified C++ name.

For example, if you had:
package foo.bar;
message Baz { message Qux {} }
Then the non-qualified version would be:
Baz_Qux
```

<a id="sym-291593"></a>

## google::protobuf::compiler::cpp::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 58 · prototype

```
std::string google::protobuf::compiler::cpp::ClassName(const EnumDescriptor * enum_descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291594"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 67 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedClassName(const Descriptor * d)
```

Комментарий исходника

```
Returns the fully qualified C++ name.

For example, if you had:
package foo.bar;
message Baz { message Qux {} }
Then the qualified ClassName for Qux would be:
::foo::bar::Baz_Qux
```

<a id="sym-291595"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 68 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedClassName(const EnumDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-291596"></a>

## google::protobuf::compiler::cpp::QualifiedExtensionName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 69 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedExtensionName(const FieldDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-291597"></a>

## google::protobuf::compiler::cpp::FieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 75 · prototype

```
std::string google::protobuf::compiler::cpp::FieldName(const FieldDescriptor * field)
```

Комментарий исходника

```
Get the (unqualified) name that should be used for this field in C++ code.
The name is coerced to lower-case to emulate proto1 behavior.  People
should be using lowercase-with-underscores style for proto field names
anyway, so normally this just returns field->name().
```

<a id="sym-291598"></a>

## google::protobuf::compiler::cpp::OneofCaseConstantName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 79 · prototype

```
std::string google::protobuf::compiler::cpp::OneofCaseConstantName(const FieldDescriptor * field)
```

Комментарий исходника

```
Requires that this field is in a oneof. Returns the (unqualified) case
constant for this field.
```

<a id="sym-291599"></a>

## google::protobuf::compiler::cpp::QualifiedOneofCaseConstantName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 81 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedOneofCaseConstantName(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns the quafilied case constant for this field.
```

<a id="sym-291600"></a>

## google::protobuf::compiler::cpp::EnumValueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 85 · prototype

```
std::string google::protobuf::compiler::cpp::EnumValueName(const EnumValueDescriptor * enum_value)
```

Комментарий исходника

```
Get the (unqualified) name that should be used for this enum value in C++
code.
```

<a id="sym-291601"></a>

## google::protobuf::compiler::cpp::StripProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/cpp/cpp_names.h, строка 88 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::StripProto(const std::string & filename)
```

Комментарий исходника

```
Strips ".proto" or ".protodevel" from the end of a filename.
```

<a id="sym-291602"></a>

## google::protobuf::compiler::csharp::WriteMessageDocComment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_doc_comment.h, строка 42 · prototype

```
void google::protobuf::compiler::csharp::WriteMessageDocComment(io::Printer * printer,const Descriptor * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-291603"></a>

## google::protobuf::compiler::csharp::WritePropertyDocComment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_doc_comment.h, строка 43 · prototype

```
void google::protobuf::compiler::csharp::WritePropertyDocComment(io::Printer * printer,const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-291604"></a>

## google::protobuf::compiler::csharp::WriteEnumDocComment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_doc_comment.h, строка 44 · prototype

```
void google::protobuf::compiler::csharp::WriteEnumDocComment(io::Printer * printer,const EnumDescriptor * enumDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291605"></a>

## google::protobuf::compiler::csharp::WriteEnumValueDocComment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_doc_comment.h, строка 45 · prototype

```
void google::protobuf::compiler::csharp::WriteEnumValueDocComment(io::Printer * printer,const EnumValueDescriptor * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-291606"></a>

## google::protobuf::compiler::csharp::WriteMethodDocComment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_doc_comment.h, строка 46 · prototype

```
void google::protobuf::compiler::csharp::WriteMethodDocComment(io::Printer * printer,const MethodDescriptor * method)
```

Реализация для этой записи пока не установлена.

<a id="sym-291607"></a>

## google::protobuf::compiler::csharp::Generator::Generator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_generator.h, строка 53 · prototype

```
google::protobuf::compiler::csharp::Generator::Generator()
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается Generator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291608"></a>

## google::protobuf::compiler::csharp::Generator::~Generator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_generator.h, строка 54 · prototype

```
google::protobuf::compiler::csharp::Generator::~Generator()
```

Реализация для этой записи пока не установлена.

<a id="sym-291609"></a>

## google::protobuf::compiler::csharp::Generator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_generator.h, строка 55 · prototype

```
bool google::protobuf::compiler::csharp::Generator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291610"></a>

## google::protobuf::compiler::csharp::Generator::GetSupportedFeatures

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_generator.h, строка 60 · prototype

```
uint64_t google::protobuf::compiler::csharp::Generator::GetSupportedFeatures() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291611"></a>

## google::protobuf::compiler::csharp::GetFileNamespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_names.h, строка 63 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::GetFileNamespace(const FileDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The namespace to use for given file descriptor.
```

<a id="sym-291612"></a>

## google::protobuf::compiler::csharp::GetClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_names.h, строка 70 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::GetClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified C# class name.
```

<a id="sym-291613"></a>

## google::protobuf::compiler::csharp::GetReflectionClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_names.h, строка 80 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::GetReflectionClassName(const FileDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291614"></a>

## google::protobuf::compiler::csharp::GetOutputFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_names.h, строка 96 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::GetOutputFile(const FileDescriptor * descriptor,const std::string file_extension,const bool generate_directories,const std::string base_namespace,std::string * error)
```

Комментарий исходника

```
Generates output file name for given file descriptor. If generate_directories
is true, the output file will be put under directory corresponding to file's
namespace. base_namespace can be used to strip some of the top level
directories. E.g. for file with namespace "Bar.Foo" and base_namespace="Bar",
the resulting file will be put under directory "Foo" (and not "Bar/Foo").

Requires:
descriptor != NULL
error != NULL

Returns:
The file name to use as output file for given file descriptor. In case
of failure, this function will return empty string and error parameter
will contain the error message.
```

<a id="sym-291615"></a>

## google::protobuf::compiler::csharp::Options::Options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/csharp/csharp_options.h, строка 43 · function

```
google::protobuf::compiler::csharp::Options::Options()
```

AST · строки 43–49

```
43 Инициализирует — : file_extension(".cs"), base_namespace(""), base_namespace_specified(false), internal_access(false), serializable(false)
48 Пустое тело функции.
```

<a id="sym-291616"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::SourceTreeDescriptorDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 84 · prototype

```
google::protobuf::compiler::SourceTreeDescriptorDatabase::SourceTreeDescriptorDatabase(SourceTree * source_tree)
```

Вхождение вызова · строки 84–84

```
84 В теле другой функции вызывается SourceTreeDescriptorDatabase(SourceTree* source_tree). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291617"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::SourceTreeDescriptorDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 88 · prototype

```
google::protobuf::compiler::SourceTreeDescriptorDatabase::SourceTreeDescriptorDatabase(SourceTree * source_tree,DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
If non-NULL, fallback_database will be checked if a file doesn't exist in
the specified source_tree.
```

<a id="sym-291618"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::RecordErrorsTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 96 · function

```
void google::protobuf::compiler::SourceTreeDescriptorDatabase::RecordErrorsTo(MultiFileErrorCollector * error_collector)
```

Выполняет присваивание error_collector_ из error_collector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–98

```
97 Записывает в error_collector_ значение error_collector
```

<a id="sym-291619"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::GetValidationErrorCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 104 · function

```
DescriptorPool::ErrorCollector * google::protobuf::compiler::SourceTreeDescriptorDatabase::GetValidationErrorCollector()
```

AST · строки 104–107

```
105 Записывает в using_validation_error_collector_ значение true
106 Возвращает &validation_error_collector_
```

<a id="sym-291620"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileByName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 110 · prototype

```
bool google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-291621"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileContainingSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 112 · prototype

```
bool google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-291622"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileContainingExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 114 · prototype

```
bool google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-291623"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::ValidationErrorCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 128 · prototype

```
google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::ValidationErrorCollector(SourceTreeDescriptorDatabase * owner)
```

Вхождение вызова · строки 128–128

```
128 В теле другой функции вызывается ValidationErrorCollector(SourceTreeDescriptorDatabase* owner). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291624"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::AddError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 132 · prototype

```
void google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::AddError(const std::string & filename,const std::string & element_name,const Message * descriptor,ErrorLocation location,const std::string & message)
```

Комментарий исходника

```
implements ErrorCollector ---------------------------------------
```

<a id="sym-291625"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::AddWarning

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 136 · prototype

```
void google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::AddWarning(const std::string & filename,const std::string & element_name,const Message * descriptor,ErrorLocation location,const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-291626"></a>

## google::protobuf::compiler::Importer::Importer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 161 · prototype

```
google::protobuf::compiler::Importer::Importer(SourceTree * source_tree,MultiFileErrorCollector * error_collector)
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается Importer(SourceTree* source_tree, MultiFileErrorCollector* error_collector). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291627"></a>

## google::protobuf::compiler::Importer::~Importer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 162 · prototype

```
google::protobuf::compiler::Importer::~Importer()
```

Реализация для этой записи пока не установлена.

<a id="sym-291628"></a>

## google::protobuf::compiler::Importer::Import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 177 · prototype

```
const FileDescriptor * google::protobuf::compiler::Importer::Import(const std::string & filename)
```

Комментарий исходника

```
Import the given file and build a FileDescriptor representing it.  If
the file is already in the DescriptorPool, the existing FileDescriptor
will be returned.  The FileDescriptor is property of the DescriptorPool,
and will remain valid until it is destroyed.  If any errors occur, they
will be reported using the error collector and Import() will return NULL.

A particular Importer object will only report errors for a particular
file once.  All future attempts to import the same file will return NULL
without reporting any errors.  The idea is that you might want to import
a lot of files without seeing the same errors over and over again.  If
you want to see errors for the same files repeatedly, you can use a
separate Importer object to import each one (but use the same
DescriptorPool so that they can be cross-linked).
```

<a id="sym-291629"></a>

## google::protobuf::compiler::Importer::pool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 181 · function

```
const DescriptorPool * google::protobuf::compiler::Importer::pool() const
```

Применяет унарный оператор & к pool_ и возвращает результат.

AST · строки 181–181

```
181 Возвращает &pool_
```

<a id="sym-291630"></a>

## google::protobuf::compiler::Importer::AddUnusedImportTrackFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 183 · prototype

```
void google::protobuf::compiler::Importer::AddUnusedImportTrackFile(const std::string & file_name,bool is_error=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-291631"></a>

## google::protobuf::compiler::Importer::ClearUnusedImportTrackFiles

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 185 · prototype

```
void google::protobuf::compiler::Importer::ClearUnusedImportTrackFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-291632"></a>

## google::protobuf::compiler::Importer::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 192 · prototype

```
google::protobuf::compiler::Importer::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Importer)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291633"></a>

## google::protobuf::compiler::MultiFileErrorCollector::MultiFileErrorCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 199 · function

```
google::protobuf::compiler::MultiFileErrorCollector::MultiFileErrorCollector()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-291634"></a>

## google::protobuf::compiler::MultiFileErrorCollector::~MultiFileErrorCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 200 · prototype

```
google::protobuf::compiler::MultiFileErrorCollector::~MultiFileErrorCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-291635"></a>

## google::protobuf::compiler::MultiFileErrorCollector::AddError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 204 · prototype

```
void google::protobuf::compiler::MultiFileErrorCollector::AddError(const std::string & filename,int line,int column,const std::string & message)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-291636"></a>

## google::protobuf::compiler::MultiFileErrorCollector::AddWarning

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 207 · function

```
void google::protobuf::compiler::MultiFileErrorCollector::AddWarning(const std::string &,int,int,const std::string &)
```

AST · строки 207–208

```
208 Пустое тело функции.
```

<a id="sym-291637"></a>

## google::protobuf::compiler::MultiFileErrorCollector::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 211 · prototype

```
google::protobuf::compiler::MultiFileErrorCollector::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MultiFileErrorCollector)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291638"></a>

## google::protobuf::compiler::SourceTree::SourceTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 220 · function

```
google::protobuf::compiler::SourceTree::SourceTree()
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-291639"></a>

## google::protobuf::compiler::SourceTree::~SourceTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 221 · prototype

```
google::protobuf::compiler::SourceTree::~SourceTree()
```

Реализация для этой записи пока не установлена.

<a id="sym-291640"></a>

## google::protobuf::compiler::SourceTree::Open

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 227 · prototype

```
io::ZeroCopyInputStream * google::protobuf::compiler::SourceTree::Open(const std::string & filename)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-291641"></a>

## google::protobuf::compiler::SourceTree::GetLastErrorMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 234 · prototype

```
std::string google::protobuf::compiler::SourceTree::GetLastErrorMessage()
```

Комментарий исходника

```
If Open() returns NULL, calling this method immediately will return an
description of the error.
Subclasses should implement this method and return a meaningful value for
better error reporting.
TODO(xiaofeng): change this to a pure virtual function.
```

<a id="sym-291642"></a>

## google::protobuf::compiler::SourceTree::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 237 · prototype

```
google::protobuf::compiler::SourceTree::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(SourceTree)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291643"></a>

## google::protobuf::compiler::DiskSourceTree::DiskSourceTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 245 · prototype

```
google::protobuf::compiler::DiskSourceTree::DiskSourceTree()
```

Вхождение вызова · строки 245–245

```
245 В теле другой функции вызывается DiskSourceTree(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291644"></a>

## google::protobuf::compiler::DiskSourceTree::MapPath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 264 · prototype

```
void google::protobuf::compiler::DiskSourceTree::MapPath(const std::string & virtual_path,const std::string & disk_path)
```

Комментарий исходника

```
Map a path on disk to a location in the SourceTree.  The path may be
either a file or a directory.  If it is a directory, the entire tree
under it will be mapped to the given virtual location.  To map a directory
to the root of the source tree, pass an empty string for virtual_path.

If multiple mapped paths apply when opening a file, they will be searched
in order.  For example, if you do:
MapPath("bar", "foo/bar");
MapPath("", "baz");
and then you do:
Open("bar/qux");
the DiskSourceTree will first try to open foo/bar/qux, then baz/bar/qux,
returning the first one that opens successfully.

disk_path may be an absolute path or relative to the current directory,
just like a path you'd pass to open().
```

<a id="sym-291645"></a>

## google::protobuf::compiler::DiskSourceTree::DiskFileToVirtualFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 294 · prototype

```
DiskFileToVirtualFileResult google::protobuf::compiler::DiskSourceTree::DiskFileToVirtualFile(const std::string & disk_file,std::string * virtual_file,std::string * shadowing_disk_file)
```

Комментарий исходника

```
Given a path to a file on disk, find a virtual path mapping to that
file.  The first mapping created with MapPath() whose disk_path contains
the filename is used.  However, that virtual path may not actually be
usable to open the given file.  Possible return values are:
* SUCCESS: The mapping was found.  *virtual_file is filled in so that
calling Open(*virtual_file) will open the file named by disk_file.
* SHADOWED: A mapping was found, but using Open() to open this virtual
path will end up returning some different file.  This is because some
other mapping with a higher precedence also matches this virtual path
and maps it to a different file that exists on disk.  *virtual_file
is filled in as it would be in the SUCCESS case.  *shadowing_disk_file
is filled in with the disk path of the file which would be opened if
you were to call Open(*virtual_file).
* CANNOT_OPEN: The mapping was found and was not shadowed, but the
file specified cannot be opened.  When this value is returned,
errno will indicate the reason the file cannot be opened.  *virtual_file
will be set to the virtual path as in the SUCCESS case, even though
it is not useful.
* NO_MAPPING: Indicates that no mapping was found which contains this
file.
```

<a id="sym-291646"></a>

## google::protobuf::compiler::DiskSourceTree::VirtualFileToDiskFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 301 · prototype

```
bool google::protobuf::compiler::DiskSourceTree::VirtualFileToDiskFile(const std::string & virtual_file,std::string * disk_file)
```

Комментарий исходника

```
Given a virtual path, find the path to the file on disk.
Return true and update disk_file with the on-disk path if the file exists.
Return false and leave disk_file untouched if the file doesn't exist.
```

<a id="sym-291647"></a>

## google::protobuf::compiler::DiskSourceTree::Open

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 305 · prototype

```
io::ZeroCopyInputStream * google::protobuf::compiler::DiskSourceTree::Open(const std::string & filename)
```

Комментарий исходника

```
implements SourceTree -------------------------------------------
```

<a id="sym-291648"></a>

## google::protobuf::compiler::DiskSourceTree::GetLastErrorMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 307 · prototype

```
std::string google::protobuf::compiler::DiskSourceTree::GetLastErrorMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-291649"></a>

## google::protobuf::compiler::DiskSourceTree::Mapping::Mapping

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 314 · function

```
google::protobuf::compiler::DiskSourceTree::Mapping::Mapping(const std::string & virtual_path_param,const std::string & disk_path_param)
```

AST · строки 314–316

```
316 Инициализирует — : virtual_path(virtual_path_param), disk_path(disk_path_param)
316 Пустое тело функции.
```

<a id="sym-291650"></a>

## google::protobuf::compiler::DiskSourceTree::OpenVirtualFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 323 · prototype

```
io::ZeroCopyInputStream * google::protobuf::compiler::DiskSourceTree::OpenVirtualFile(const std::string & virtual_file,std::string * disk_file)
```

Комментарий исходника

```
Like Open(), but returns the on-disk path in disk_file if disk_file is
non-NULL and the file could be successfully opened.
```

<a id="sym-291651"></a>

## google::protobuf::compiler::DiskSourceTree::OpenDiskFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 327 · prototype

```
io::ZeroCopyInputStream * google::protobuf::compiler::DiskSourceTree::OpenDiskFile(const std::string & filename)
```

Комментарий исходника

```
Like Open() but given the actual on-disk path.
```

<a id="sym-291652"></a>

## google::protobuf::compiler::DiskSourceTree::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/importer.h, строка 329 · prototype

```
google::protobuf::compiler::DiskSourceTree::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(DiskSourceTree)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291653"></a>

## google::protobuf::compiler::java::JavaGenerator::JavaGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_generator.h, строка 57 · prototype

```
google::protobuf::compiler::java::JavaGenerator::JavaGenerator()
```

Вхождение вызова · строки 57–57

```
57 В теле другой функции вызывается JavaGenerator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291654"></a>

## google::protobuf::compiler::java::JavaGenerator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_generator.h, строка 61 · prototype

```
bool google::protobuf::compiler::java::JavaGenerator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * context,std::string * error) const
```

Комментарий исходника

```
implements CodeGenerator ----------------------------------------
```

<a id="sym-291655"></a>

## google::protobuf::compiler::java::JavaGenerator::GetSupportedFeatures

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_generator.h, строка 64 · prototype

```
uint64_t google::protobuf::compiler::java::JavaGenerator::GetSupportedFeatures() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291656"></a>

## google::protobuf::compiler::java::JavaGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_generator.h, строка 67 · prototype

```
google::protobuf::compiler::java::JavaGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(JavaGenerator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291657"></a>

## google::protobuf::compiler::java::KotlinGenerator::KotlinGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_kotlin_generator.h, строка 54 · prototype

```
google::protobuf::compiler::java::KotlinGenerator::KotlinGenerator()
```

Вхождение вызова · строки 54–54

```
54 В теле другой функции вызывается KotlinGenerator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291658"></a>

## google::protobuf::compiler::java::KotlinGenerator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_kotlin_generator.h, строка 58 · prototype

```
bool google::protobuf::compiler::java::KotlinGenerator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * context,std::string * error) const
```

Комментарий исходника

```
implements CodeGenerator ----------------------------------------
```

<a id="sym-291659"></a>

## google::protobuf::compiler::java::KotlinGenerator::GetSupportedFeatures

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_kotlin_generator.h, строка 61 · prototype

```
uint64_t google::protobuf::compiler::java::KotlinGenerator::GetSupportedFeatures() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291660"></a>

## google::protobuf::compiler::java::KotlinGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_kotlin_generator.h, строка 64 · prototype

```
google::protobuf::compiler::java::KotlinGenerator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(KotlinGenerator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291661"></a>

## google::protobuf::compiler::java::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_names.h, строка 60 · prototype

```
std::string google::protobuf::compiler::java::ClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified Java class name.
```

<a id="sym-291662"></a>

## google::protobuf::compiler::java::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_names.h, строка 67 · prototype

```
std::string google::protobuf::compiler::java::ClassName(const EnumDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified Java class name.
```

<a id="sym-291663"></a>

## google::protobuf::compiler::java::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_names.h, строка 74 · prototype

```
std::string google::protobuf::compiler::java::ClassName(const FileDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified Java class name.
```

<a id="sym-291664"></a>

## google::protobuf::compiler::java::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_names.h, строка 81 · prototype

```
std::string google::protobuf::compiler::java::ClassName(const ServiceDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified Java class name.
```

<a id="sym-291665"></a>

## google::protobuf::compiler::java::FileJavaPackage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_names.h, строка 88 · prototype

```
std::string google::protobuf::compiler::java::FileJavaPackage(const FileDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
Java package name.
```

<a id="sym-291666"></a>

## google::protobuf::compiler::java::CapitalizedFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/java/java_names.h, строка 94 · prototype

```
std::string google::protobuf::compiler::java::CapitalizedFieldName(const FieldDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL
Returns:
Capitalized camel case name field name.
```

<a id="sym-291667"></a>

## google::protobuf::compiler::js::GeneratorOptions::GeneratorOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 78 · function

```
google::protobuf::compiler::js::GeneratorOptions::GeneratorOptions()
```

AST · строки 78–88

```
79 Инициализирует — : output_dir("."), namespace_prefix(""), binary(false), import_style(kImportClosure), add_require_for_enums(false), testonly(false), library(""), extension(".js"), one_output_file_per_input_file(false), annotate_code(false)
88 Пустое тело функции.
```

<a id="sym-291668"></a>

## google::protobuf::compiler::js::GeneratorOptions::ParseFromOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 90 · prototype

```
bool google::protobuf::compiler::js::GeneratorOptions::ParseFromOptions(const std::vector<std::pair<std::string,std::string>> & options,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-291669"></a>

## google::protobuf::compiler::js::GeneratorOptions::GetFileNameExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 95 · function

```
std::string google::protobuf::compiler::js::GeneratorOptions::GetFileNameExtension() const
```

AST · строки 95–97

```
96 Возвращает import_style == kImportClosure ? extension : "_pb.js"
```

<a id="sym-291670"></a>

## google::protobuf::compiler::js::GeneratorOptions::output_mode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 109 · prototype

```
OutputMode google::protobuf::compiler::js::GeneratorOptions::output_mode() const
```

Комментарий исходника

```
Indicates how to output the generated code based on the provided options.
```

<a id="sym-291671"></a>

## google::protobuf::compiler::js::Generator::Generator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 139 · function

```
google::protobuf::compiler::js::Generator::Generator()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-291672"></a>

## google::protobuf::compiler::js::Generator::~Generator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 140 · function

```
google::protobuf::compiler::js::Generator::~Generator()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-291673"></a>

## google::protobuf::compiler::js::Generator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 142 · function

```
bool google::protobuf::compiler::js::Generator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * context,std::string * error) const
```

AST · строки 142–146

```
144 Записывает в *error значение "Unimplemented Generate() method. Call GenerateAll() instead."
145 Возвращает false
```

<a id="sym-291674"></a>

## google::protobuf::compiler::js::Generator::HasGenerateAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 148 · function

```
bool google::protobuf::compiler::js::Generator::HasGenerateAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–148

```
148 Возвращает true
```

<a id="sym-291675"></a>

## google::protobuf::compiler::js::Generator::GenerateAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 150 · prototype

```
bool google::protobuf::compiler::js::Generator::GenerateAll(const std::vector<const FileDescriptor * > & files,const std::string & parameter,GeneratorContext * context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291676"></a>

## google::protobuf::compiler::js::Generator::GetSupportedFeatures

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 154 · function

```
uint64 google::protobuf::compiler::js::Generator::GetSupportedFeatures() const
```

AST · строки 154–156

```
155 Возвращает FEATURE_PROTO3_OPTIONAL
```

<a id="sym-291677"></a>

## google::protobuf::compiler::js::Generator::GenerateHeader

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 159 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateHeader(const GeneratorOptions & options,const FileDescriptor * file,io::Printer * printer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291678"></a>

## google::protobuf::compiler::js::Generator::FindProvides

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 163 · prototype

```
void google::protobuf::compiler::js::Generator::FindProvides(const GeneratorOptions & options,io::Printer * printer,const std::vector<const FileDescriptor * > & file,std::set<std::string> * provided) const
```

Комментарий исходника

```
Generate goog.provides() calls.
```

<a id="sym-291679"></a>

## google::protobuf::compiler::js::Generator::FindProvidesForFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 166 · prototype

```
void google::protobuf::compiler::js::Generator::FindProvidesForFile(const GeneratorOptions & options,io::Printer * printer,const FileDescriptor * file,std::set<std::string> * provided) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291680"></a>

## google::protobuf::compiler::js::Generator::FindProvidesForMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 169 · prototype

```
void google::protobuf::compiler::js::Generator::FindProvidesForMessage(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc,std::set<std::string> * provided) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291681"></a>

## google::protobuf::compiler::js::Generator::FindProvidesForEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 172 · prototype

```
void google::protobuf::compiler::js::Generator::FindProvidesForEnum(const GeneratorOptions & options,io::Printer * printer,const EnumDescriptor * enumdesc,std::set<std::string> * provided) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291682"></a>

## google::protobuf::compiler::js::Generator::FindProvidesForFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 176 · prototype

```
void google::protobuf::compiler::js::Generator::FindProvidesForFields(const GeneratorOptions & options,io::Printer * printer,const std::vector<const FieldDescriptor * > & fields,std::set<std::string> * provided) const
```

Комментарий исходника

```
For extension fields at file scope.
```

<a id="sym-291683"></a>

## google::protobuf::compiler::js::Generator::GenerateProvides

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 181 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateProvides(const GeneratorOptions & options,io::Printer * printer,std::set<std::string> * provided) const
```

Комментарий исходника

```
Print the goog.provides() found by the methods above.
```

<a id="sym-291684"></a>

## google::protobuf::compiler::js::Generator::GenerateTestOnly

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 185 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateTestOnly(const GeneratorOptions & options,io::Printer * printer) const
```

Комментарий исходника

```
Generate goog.setTestOnly() if indicated.
```

<a id="sym-291685"></a>

## google::protobuf::compiler::js::Generator::GenerateRequiresForLibrary

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 189 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateRequiresForLibrary(const GeneratorOptions & options,io::Printer * printer,const std::vector<const FileDescriptor * > & files,std::set<std::string> * provided) const
```

Комментарий исходника

```
Generate goog.requires() calls.
```

<a id="sym-291686"></a>

## google::protobuf::compiler::js::Generator::GenerateRequiresForSCC

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 193 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateRequiresForSCC(const GeneratorOptions & options,io::Printer * printer,const SCC * scc,std::set<std::string> * provided) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291687"></a>

## google::protobuf::compiler::js::Generator::GenerateRequiresForExtensions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 197 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateRequiresForExtensions(const GeneratorOptions & options,io::Printer * printer,const std::vector<const FieldDescriptor * > & fields,std::set<std::string> * provided) const
```

Комментарий исходника

```
For extension fields at file scope.
```

<a id="sym-291688"></a>

## google::protobuf::compiler::js::Generator::GenerateRequiresImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 201 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateRequiresImpl(const GeneratorOptions & options,io::Printer * printer,std::set<std::string> * required,std::set<std::string> * forwards,std::set<std::string> * provided,bool require_jspb,bool require_extension,bool require_map) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291689"></a>

## google::protobuf::compiler::js::Generator::FindRequiresForMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 207 · prototype

```
void google::protobuf::compiler::js::Generator::FindRequiresForMessage(const GeneratorOptions & options,const Descriptor * desc,std::set<std::string> * required,std::set<std::string> * forwards,bool * have_message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291690"></a>

## google::protobuf::compiler::js::Generator::FindRequiresForField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 212 · prototype

```
void google::protobuf::compiler::js::Generator::FindRequiresForField(const GeneratorOptions & options,const FieldDescriptor * field,std::set<std::string> * required,std::set<std::string> * forwards) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291691"></a>

## google::protobuf::compiler::js::Generator::FindRequiresForExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 216 · prototype

```
void google::protobuf::compiler::js::Generator::FindRequiresForExtension(const GeneratorOptions & options,const FieldDescriptor * field,std::set<std::string> * required,std::set<std::string> * forwards) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291692"></a>

## google::protobuf::compiler::js::Generator::GenerateFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 223 · prototype

```
bool google::protobuf::compiler::js::Generator::GenerateFile(const FileDescriptor * file,const GeneratorOptions & options,GeneratorContext * context,bool use_short_name) const
```

Комментарий исходника

```
Generate all things in a proto file into one file.
If use_short_name is true, the generated file's name will only be short
name that without directory, otherwise filename equals file->name()
```

<a id="sym-291693"></a>

## google::protobuf::compiler::js::Generator::GenerateFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 225 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateFile(const GeneratorOptions & options,io::Printer * printer,const FileDescriptor * file) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291694"></a>

## google::protobuf::compiler::js::Generator::GenerateFilesInDepOrder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 230 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateFilesInDepOrder(const GeneratorOptions & options,io::Printer * printer,const std::vector<const FileDescriptor * > & file) const
```

Комментарий исходника

```
Generate definitions for all message classes and enums in all files,
processing the files in dependence order.
```

<a id="sym-291695"></a>

## google::protobuf::compiler::js::Generator::GenerateFileAndDeps

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 234 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateFileAndDeps(const GeneratorOptions & options,io::Printer * printer,const FileDescriptor * root,std::set<const FileDescriptor * > * all_files,std::set<const FileDescriptor * > * generated) const
```

Комментарий исходника

```
Helper for above.
```

<a id="sym-291696"></a>

## google::protobuf::compiler::js::Generator::GenerateClassesAndEnums

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 240 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassesAndEnums(const GeneratorOptions & options,io::Printer * printer,const FileDescriptor * file) const
```

Комментарий исходника

```
Generate definitions for all message classes and enums.
```

<a id="sym-291697"></a>

## google::protobuf::compiler::js::Generator::GenerateFieldValueExpression

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 244 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateFieldValueExpression(io::Printer * printer,const char * obj_reference,const FieldDescriptor * field,bool use_default) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291698"></a>

## google::protobuf::compiler::js::Generator::GenerateClass

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 250 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClass(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Комментарий исходника

```
Generate definition for one class.
```

<a id="sym-291699"></a>

## google::protobuf::compiler::js::Generator::GenerateClassConstructor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 252 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassConstructor(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291700"></a>

## google::protobuf::compiler::js::Generator::GenerateClassFieldInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 255 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassFieldInfo(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291701"></a>

## google::protobuf::compiler::js::Generator::GenerateClassConstructorAndDeclareExtensionFieldInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 258 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassConstructorAndDeclareExtensionFieldInfo(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291702"></a>

## google::protobuf::compiler::js::Generator::GenerateClassXid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 261 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassXid(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291703"></a>

## google::protobuf::compiler::js::Generator::GenerateOneofCaseDefinition

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 263 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateOneofCaseDefinition(const GeneratorOptions & options,io::Printer * printer,const OneofDescriptor * oneof) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291704"></a>

## google::protobuf::compiler::js::Generator::GenerateObjectTypedef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 266 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateObjectTypedef(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291705"></a>

## google::protobuf::compiler::js::Generator::GenerateClassToObject

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 269 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassToObject(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291706"></a>

## google::protobuf::compiler::js::Generator::GenerateClassFieldToObject

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 272 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassFieldToObject(const GeneratorOptions & options,io::Printer * printer,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291707"></a>

## google::protobuf::compiler::js::Generator::GenerateClassFromObject

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 275 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassFromObject(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291708"></a>

## google::protobuf::compiler::js::Generator::GenerateClassFieldFromObject

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 278 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassFieldFromObject(const GeneratorOptions & options,io::Printer * printer,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291709"></a>

## google::protobuf::compiler::js::Generator::GenerateClassRegistration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 281 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassRegistration(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291710"></a>

## google::protobuf::compiler::js::Generator::GenerateClassFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 284 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassFields(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291711"></a>

## google::protobuf::compiler::js::Generator::GenerateClassField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 286 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassField(const GeneratorOptions & options,io::Printer * printer,const FieldDescriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291712"></a>

## google::protobuf::compiler::js::Generator::GenerateClassExtensionFieldInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 288 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassExtensionFieldInfo(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291713"></a>

## google::protobuf::compiler::js::Generator::GenerateClassDeserialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 291 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassDeserialize(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291714"></a>

## google::protobuf::compiler::js::Generator::GenerateClassDeserializeBinary

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 294 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassDeserializeBinary(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291715"></a>

## google::protobuf::compiler::js::Generator::GenerateClassDeserializeBinaryField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 297 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassDeserializeBinaryField(const GeneratorOptions & options,io::Printer * printer,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291716"></a>

## google::protobuf::compiler::js::Generator::GenerateClassSerializeBinary

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 300 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassSerializeBinary(const GeneratorOptions & options,io::Printer * printer,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291717"></a>

## google::protobuf::compiler::js::Generator::GenerateClassSerializeBinaryField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 303 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateClassSerializeBinaryField(const GeneratorOptions & options,io::Printer * printer,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291718"></a>

## google::protobuf::compiler::js::Generator::GenerateEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 308 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateEnum(const GeneratorOptions & options,io::Printer * printer,const EnumDescriptor * enumdesc) const
```

Комментарий исходника

```
Generate definition for one enum.
```

<a id="sym-291719"></a>

## google::protobuf::compiler::js::Generator::GenerateExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 312 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateExtension(const GeneratorOptions & options,io::Printer * printer,const FieldDescriptor * field) const
```

Комментарий исходника

```
Generate an extension definition.
```

<a id="sym-291720"></a>

## google::protobuf::compiler::js::Generator::GenerateRepeatedPrimitiveHelperMethods

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 316 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateRepeatedPrimitiveHelperMethods(const GeneratorOptions & options,io::Printer * printer,const FieldDescriptor * field,bool untyped) const
```

Комментарий исходника

```
Generate addFoo() method for repeated primitive fields.
```

<a id="sym-291721"></a>

## google::protobuf::compiler::js::Generator::GenerateRepeatedMessageHelperMethods

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 322 · prototype

```
void google::protobuf::compiler::js::Generator::GenerateRepeatedMessageHelperMethods(const GeneratorOptions & options,io::Printer * printer,const FieldDescriptor * field) const
```

Комментарий исходника

```
Generate addFoo() method for repeated message fields.
```

<a id="sym-291722"></a>

## google::protobuf::compiler::js::Generator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/js/js_generator.h, строка 326 · prototype

```
google::protobuf::compiler::js::Generator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Generator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291723"></a>

## google::protobuf::compiler::objectivec::ObjectiveCGenerator::ObjectiveCGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_generator.h, строка 53 · prototype

```
google::protobuf::compiler::objectivec::ObjectiveCGenerator::ObjectiveCGenerator()
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается ObjectiveCGenerator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291724"></a>

## google::protobuf::compiler::objectivec::ObjectiveCGenerator::~ObjectiveCGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_generator.h, строка 54 · prototype

```
google::protobuf::compiler::objectivec::ObjectiveCGenerator::~ObjectiveCGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-291725"></a>

## google::protobuf::compiler::objectivec::ObjectiveCGenerator::ObjectiveCGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_generator.h, строка 56 · prototype

```
google::protobuf::compiler::objectivec::ObjectiveCGenerator::ObjectiveCGenerator(const ObjectiveCGenerator &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-291726"></a>

## google::protobuf::compiler::objectivec::ObjectiveCGenerator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_generator.h, строка 57 · prototype

```
ObjectiveCGenerator & google::protobuf::compiler::objectivec::ObjectiveCGenerator::operator =(const ObjectiveCGenerator &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-291727"></a>

## google::protobuf::compiler::objectivec::ObjectiveCGenerator::HasGenerateAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_generator.h, строка 60 · prototype

```
bool google::protobuf::compiler::objectivec::ObjectiveCGenerator::HasGenerateAll() const
```

Комментарий исходника

```
implements CodeGenerator ----------------------------------------
```

<a id="sym-291728"></a>

## google::protobuf::compiler::objectivec::ObjectiveCGenerator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_generator.h, строка 61 · prototype

```
bool google::protobuf::compiler::objectivec::ObjectiveCGenerator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291729"></a>

## google::protobuf::compiler::objectivec::ObjectiveCGenerator::GenerateAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_generator.h, строка 63 · prototype

```
bool google::protobuf::compiler::objectivec::ObjectiveCGenerator::GenerateAll(const std::vector<const FileDescriptor * > & files,const std::string & parameter,GeneratorContext * context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291730"></a>

## google::protobuf::compiler::objectivec::ObjectiveCGenerator::GetSupportedFeatures

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_generator.h, строка 67 · function

```
uint64_t google::protobuf::compiler::objectivec::ObjectiveCGenerator::GetSupportedFeatures() const
```

AST · строки 67–69

```
68 Возвращает FEATURE_PROTO3_OPTIONAL
```

<a id="sym-291731"></a>

## google::protobuf::compiler::objectivec::GetPackageToPrefixMappingsPath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 51 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::GetPackageToPrefixMappingsPath()
```

Комментарий исходника

```
Get/Set the path to a file to load for objc class prefix lookups.
```

<a id="sym-291732"></a>

## google::protobuf::compiler::objectivec::SetPackageToPrefixMappingsPath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 52 · prototype

```
void PROTOC_EXPORT google::protobuf::compiler::objectivec::SetPackageToPrefixMappingsPath(const std::string & file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-291733"></a>

## google::protobuf::compiler::objectivec::UseProtoPackageAsDefaultPrefix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 58 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::UseProtoPackageAsDefaultPrefix()
```

Комментарий исходника

```
Get/Set if the proto package should be used to make the default prefix for
symbols. This will then impact most of the type naming apis below. It is done
as a global to not break any other generator reusing the methods since they
are exported.
```

<a id="sym-291734"></a>

## google::protobuf::compiler::objectivec::SetUseProtoPackageAsDefaultPrefix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 59 · prototype

```
void PROTOC_EXPORT google::protobuf::compiler::objectivec::SetUseProtoPackageAsDefaultPrefix(bool on_or_off)
```

Реализация для этой записи пока не установлена.

<a id="sym-291735"></a>

## google::protobuf::compiler::objectivec::GetProtoPackagePrefixExceptionList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 63 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::GetProtoPackagePrefixExceptionList()
```

Комментарий исходника

```
Get/Set the path to a file to load as exceptions when
`UseProtoPackageAsDefaultPrefix()` is `true`. An empty string means there
should be no exceptions.
```

<a id="sym-291736"></a>

## google::protobuf::compiler::objectivec::SetProtoPackagePrefixExceptionList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 64 · prototype

```
void PROTOC_EXPORT google::protobuf::compiler::objectivec::SetProtoPackagePrefixExceptionList(const std::string & file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-291737"></a>

## google::protobuf::compiler::objectivec::Options::Options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 70 · prototype

```
google::protobuf::compiler::objectivec::Options::Options()
```

Реализация для этой записи пока не установлена.

<a id="sym-291738"></a>

## google::protobuf::compiler::objectivec::EscapeTrigraphs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 78 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::EscapeTrigraphs(const std::string & to_escape)
```

Комментарий исходника

```
Escape C++ trigraphs by escaping question marks to "\?".
```

<a id="sym-291739"></a>

## google::protobuf::compiler::objectivec::TrimWhitespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 81 · prototype

```
void PROTOC_EXPORT google::protobuf::compiler::objectivec::TrimWhitespace(StringPiece * input)
```

Комментарий исходника

```
Remove white space from either end of a StringPiece.
```

<a id="sym-291740"></a>

## google::protobuf::compiler::objectivec::IsRetainedName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 85 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::IsRetainedName(const std::string & name)
```

Комментарий исходника

```
Returns true if the name requires a ns_returns_not_retained attribute applied
to it.
```

<a id="sym-291741"></a>

## google::protobuf::compiler::objectivec::IsInitName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 89 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::IsInitName(const std::string & name)
```

Комментарий исходника

```
Returns true if the name starts with "init" and will need to have special
handling under ARC.
```

<a id="sym-291742"></a>

## google::protobuf::compiler::objectivec::FileClassPrefix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 92 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::FileClassPrefix(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the objc_class_prefix or the prefix made from the proto package.
```

<a id="sym-291743"></a>

## google::protobuf::compiler::objectivec::FilePath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 97 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::FilePath(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the path of the file we're going to generate (sans the .pb.h
extension).  The path will be dependent on the objectivec package
declared in the proto package.
```

<a id="sym-291744"></a>

## google::protobuf::compiler::objectivec::FilePathBasename

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 100 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::FilePathBasename(const FileDescriptor * file)
```

Комментарий исходника

```
Just like FilePath(), but without the directory part.
```

<a id="sym-291745"></a>

## google::protobuf::compiler::objectivec::FileClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 105 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::FileClassName(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the name of the root class we'll generate in the file.  This class
is not meant for external consumption, but instead contains helpers that
the rest of the classes need
```

<a id="sym-291746"></a>

## google::protobuf::compiler::objectivec::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 109 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::ClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
These return the fully-qualified class name corresponding to the given
descriptor.
```

<a id="sym-291747"></a>

## google::protobuf::compiler::objectivec::ClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 110 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::ClassName(const Descriptor * descriptor,std::string * out_suffix_added)
```

Реализация для этой записи пока не установлена.

<a id="sym-291748"></a>

## google::protobuf::compiler::objectivec::EnumName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 112 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::EnumName(const EnumDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291749"></a>

## google::protobuf::compiler::objectivec::EnumValueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 116 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::EnumValueName(const EnumValueDescriptor * descriptor)
```

Комментарий исходника

```
Returns the fully-qualified name of the enum value corresponding to the
the descriptor.
```

<a id="sym-291750"></a>

## google::protobuf::compiler::objectivec::EnumValueShortName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 119 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::EnumValueShortName(const EnumValueDescriptor * descriptor)
```

Комментарий исходника

```
Returns the name of the enum value corresponding to the descriptor.
```

<a id="sym-291751"></a>

## google::protobuf::compiler::objectivec::UnCamelCaseEnumShortName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 122 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::UnCamelCaseEnumShortName(const std::string & name)
```

Комментарий исходника

```
Reverse what an enum does.
```

<a id="sym-291752"></a>

## google::protobuf::compiler::objectivec::ExtensionMethodName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 126 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::ExtensionMethodName(const FieldDescriptor * descriptor)
```

Комментарий исходника

```
Returns the name to use for the extension (used as the method off the file's
Root class).
```

<a id="sym-291753"></a>

## google::protobuf::compiler::objectivec::FieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 129 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::FieldName(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns the transformed field name.
```

<a id="sym-291754"></a>

## google::protobuf::compiler::objectivec::FieldNameCapitalized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 130 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::FieldNameCapitalized(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-291755"></a>

## google::protobuf::compiler::objectivec::OneofEnumName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 133 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::OneofEnumName(const OneofDescriptor * descriptor)
```

Комментарий исходника

```
Returns the transformed oneof name.
```

<a id="sym-291756"></a>

## google::protobuf::compiler::objectivec::OneofName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 134 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::OneofName(const OneofDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291757"></a>

## google::protobuf::compiler::objectivec::OneofNameCapitalized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 135 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::OneofNameCapitalized(const OneofDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-291758"></a>

## google::protobuf::compiler::objectivec::ObjCClass

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 139 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::ObjCClass(const std::string & class_name)
```

Комментарий исходника

```
Returns a symbol that can be used in C code to refer to an Objective C
class without initializing the class.
```

<a id="sym-291759"></a>

## google::protobuf::compiler::objectivec::ObjCClassDeclaration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 143 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::ObjCClassDeclaration(const std::string & class_name)
```

Комментарий исходника

```
Declares an Objective C class without initializing the class so that it can
be refrerred to by ObjCClass.
```

<a id="sym-291760"></a>

## google::protobuf::compiler::objectivec::HasPreservingUnknownEnumSemantics

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 145 · function

```
bool google::protobuf::compiler::objectivec::HasPreservingUnknownEnumSemantics(const FileDescriptor * file)
```

AST · строки 145–147

```
146 Возвращает file->syntax() == FileDescriptor::SYNTAX_PROTO3
```

<a id="sym-291761"></a>

## google::protobuf::compiler::objectivec::IsMapEntryMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 149 · function

```
bool google::protobuf::compiler::objectivec::IsMapEntryMessage(const Descriptor * descriptor)
```

AST · строки 149–151

```
150 Возвращает descriptor->options().map_entry()
```

<a id="sym-291762"></a>

## google::protobuf::compiler::objectivec::UnCamelCaseFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 154 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::UnCamelCaseFieldName(const std::string & name,const FieldDescriptor * field)
```

Комментарий исходника

```
Reverse of the above.
```

<a id="sym-291763"></a>

## google::protobuf::compiler::objectivec::GetOptionalDeprecatedAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 178 · function

```
std::string google::protobuf::compiler::objectivec::GetOptionalDeprecatedAttribute(const TDescriptor * descriptor,const FileDescriptor * file=NULL,bool preSpace=true,bool postNewline=false)
```

AST · строки 178–212

```
182 Объявляет — bool isDeprecated = descriptor->options().deprecated();
186 Объявляет — bool isFileLevelDeprecation = false;
187 Если (!isDeprecated && file)
188   Записывает в isFileLevelDeprecation значение file->options().deprecated()
189   Записывает в isDeprecated значение isFileLevelDeprecation
191 Если (isDeprecated)
192   Объявляет — std::string message;
193   Объявляет — const FileDescriptor* sourceFile = descriptor->file();
194   Если (isFileLevelDeprecation)
195     Записывает в message значение sourceFile->name() + " is deprecated."
196   Иначе
197     Записывает в message значение descriptor->full_name() + " is deprecated (see " + sourceFile->name() + ")."
201   Объявляет — std::string result = std::string("GPB_DEPRECATED_MSG(\"") + message + "\")";
202   Если (preSpace)
203     Вызывает result.insert(0, " ")
205   Если (postNewline)
206     Вызывает result.append("\n")
208   Возвращает result
209 Иначе
210   Возвращает ""
```

<a id="sym-291764"></a>

## google::protobuf::compiler::objectivec::GetCapitalizedType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 214 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::GetCapitalizedType(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-291765"></a>

## google::protobuf::compiler::objectivec::GetObjectiveCType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 217 · prototype

```
ObjectiveCType PROTOC_EXPORT google::protobuf::compiler::objectivec::GetObjectiveCType(FieldDescriptor::Type field_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-291766"></a>

## google::protobuf::compiler::objectivec::GetObjectiveCType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 219 · function

```
ObjectiveCType google::protobuf::compiler::objectivec::GetObjectiveCType(const FieldDescriptor * field)
```

AST · строки 219–221

```
220 Возвращает GetObjectiveCType(field->type())
```

<a id="sym-291767"></a>

## google::protobuf::compiler::objectivec::IsPrimitiveType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 223 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::IsPrimitiveType(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-291768"></a>

## google::protobuf::compiler::objectivec::IsReferenceType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 224 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::IsReferenceType(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-291769"></a>

## google::protobuf::compiler::objectivec::GPBGenericValueFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 227 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::GPBGenericValueFieldName(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-291770"></a>

## google::protobuf::compiler::objectivec::DefaultValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 228 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::DefaultValue(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-291771"></a>

## google::protobuf::compiler::objectivec::HasNonZeroDefaultValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 229 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::HasNonZeroDefaultValue(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-291772"></a>

## google::protobuf::compiler::objectivec::BuildFlagsString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 232 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::BuildFlagsString(const FlagType type,const std::vector<std::string> & strings)
```

Реализация для этой записи пока не установлена.

<a id="sym-291773"></a>

## google::protobuf::compiler::objectivec::BuildCommentsString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 236 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::BuildCommentsString(const SourceLocation & location,bool prefer_single_line)
```

Комментарий исходника

```
Builds HeaderDoc/appledoc style comments out of the comments in the .proto
file.
```

<a id="sym-291774"></a>

## google::protobuf::compiler::objectivec::ProtobufFrameworkImportSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 245 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::objectivec::ProtobufFrameworkImportSymbol(const std::string & framework_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-291775"></a>

## google::protobuf::compiler::objectivec::IsProtobufLibraryBundledProtoFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 249 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::IsProtobufLibraryBundledProtoFile(const FileDescriptor * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291776"></a>

## google::protobuf::compiler::objectivec::ValidateObjCClassPrefixes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 254 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::ValidateObjCClassPrefixes(const std::vector<const FileDescriptor * > & files,const Options & validation_options,std::string * out_error)
```

Комментарий исходника

```
Checks the prefix for the given files and outputs any warnings as needed. If
there are flat out errors, then out_error is filled in with the first error
and the result is false.
```

<a id="sym-291777"></a>

## google::protobuf::compiler::objectivec::ValidateObjCClassPrefixes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 259 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::ValidateObjCClassPrefixes(const std::vector<const FileDescriptor * > & files,std::string * out_error)
```

Комментарий исходника

```
Same was the other ValidateObjCClassPrefixes() calls, but the options all
come from the environment variables.
```

<a id="sym-291778"></a>

## google::protobuf::compiler::objectivec::TextFormatDecodeData::TextFormatDecodeData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 266 · prototype

```
google::protobuf::compiler::objectivec::TextFormatDecodeData::TextFormatDecodeData()
```

Вхождение вызова · строки 266–266

```
266 В теле другой функции вызывается TextFormatDecodeData(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291779"></a>

## google::protobuf::compiler::objectivec::TextFormatDecodeData::~TextFormatDecodeData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 267 · prototype

```
google::protobuf::compiler::objectivec::TextFormatDecodeData::~TextFormatDecodeData()
```

Реализация для этой записи пока не установлена.

<a id="sym-291780"></a>

## google::protobuf::compiler::objectivec::TextFormatDecodeData::TextFormatDecodeData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 269 · prototype

```
google::protobuf::compiler::objectivec::TextFormatDecodeData::TextFormatDecodeData(const TextFormatDecodeData &)
```

Явное объявление · строки 269–269

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-291781"></a>

## google::protobuf::compiler::objectivec::TextFormatDecodeData::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 270 · prototype

```
TextFormatDecodeData & google::protobuf::compiler::objectivec::TextFormatDecodeData::operator =(const TextFormatDecodeData &)
```

Явное объявление · строки 270–270

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-291782"></a>

## google::protobuf::compiler::objectivec::TextFormatDecodeData::AddString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 272 · prototype

```
void google::protobuf::compiler::objectivec::TextFormatDecodeData::AddString(int32_t key,const std::string & input_for_decode,const std::string & desired_output)
```

Реализация для этой записи пока не установлена.

<a id="sym-291783"></a>

## google::protobuf::compiler::objectivec::TextFormatDecodeData::num_entries

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 274 · function

```
size_t google::protobuf::compiler::objectivec::TextFormatDecodeData::num_entries() const
```

Возвращает результат entries_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает entries_.size()
```

<a id="sym-291784"></a>

## google::protobuf::compiler::objectivec::TextFormatDecodeData::Data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 275 · prototype

```
std::string google::protobuf::compiler::objectivec::TextFormatDecodeData::Data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291785"></a>

## google::protobuf::compiler::objectivec::TextFormatDecodeData::DecodeDataForString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 277 · prototype

```
std::string google::protobuf::compiler::objectivec::TextFormatDecodeData::DecodeDataForString(const std::string & input_for_decode,const std::string & desired_output)
```

Реализация для этой записи пока не установлена.

<a id="sym-291786"></a>

## google::protobuf::compiler::objectivec::LineConsumer::LineConsumer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 288 · prototype

```
google::protobuf::compiler::objectivec::LineConsumer::LineConsumer()
```

Вхождение вызова · строки 288–288

```
288 В теле другой функции вызывается LineConsumer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291787"></a>

## google::protobuf::compiler::objectivec::LineConsumer::~LineConsumer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 289 · prototype

```
google::protobuf::compiler::objectivec::LineConsumer::~LineConsumer()
```

Реализация для этой записи пока не установлена.

<a id="sym-291788"></a>

## google::protobuf::compiler::objectivec::LineConsumer::ConsumeLine

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 290 · prototype

```
bool google::protobuf::compiler::objectivec::LineConsumer::ConsumeLine(const StringPiece & line,std::string * out_error)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-291789"></a>

## google::protobuf::compiler::objectivec::ParseSimpleFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 293 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::ParseSimpleFile(const std::string & path,LineConsumer * line_consumer,std::string * out_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-291790"></a>

## google::protobuf::compiler::objectivec::ParseSimpleStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 297 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::ParseSimpleStream(io::ZeroCopyInputStream & input_stream,const std::string & stream_name,LineConsumer * line_consumer,std::string * out_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-291791"></a>

## google::protobuf::compiler::objectivec::ImportWriter::ImportWriter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 306 · prototype

```
google::protobuf::compiler::objectivec::ImportWriter::ImportWriter(const std::string & generate_for_named_framework,const std::string & named_framework_to_proto_path_mappings_path,const std::string & runtime_import_prefix,bool include_wkt_imports)
```

Вхождение вызова · строки 306–309

```
306 В теле другой функции вызывается ImportWriter(const std::string& generate_for_named_framework, const std::string& named_framework_to_proto_path_mappings_path, const std::string& runtime_import_prefix, bool include_wkt_imports). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291792"></a>

## google::protobuf::compiler::objectivec::ImportWriter::~ImportWriter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 310 · prototype

```
google::protobuf::compiler::objectivec::ImportWriter::~ImportWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-291793"></a>

## google::protobuf::compiler::objectivec::ImportWriter::AddFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 312 · prototype

```
void google::protobuf::compiler::objectivec::ImportWriter::AddFile(const FileDescriptor * file,const std::string & header_extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-291794"></a>

## google::protobuf::compiler::objectivec::ImportWriter::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 313 · prototype

```
void google::protobuf::compiler::objectivec::ImportWriter::Print(io::Printer * printer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291795"></a>

## google::protobuf::compiler::objectivec::ImportWriter::PrintRuntimeImports

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 315 · prototype

```
void google::protobuf::compiler::objectivec::ImportWriter::PrintRuntimeImports(io::Printer * printer,const std::vector<std::string> & header_to_import,const std::string & runtime_import_prefix,bool default_cpp_symbol=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-291796"></a>

## google::protobuf::compiler::objectivec::ImportWriter::ProtoFrameworkCollector::ProtoFrameworkCollector

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 323 · function

```
google::protobuf::compiler::objectivec::ImportWriter::ProtoFrameworkCollector::ProtoFrameworkCollector(std::map<std::string,std::string> * inout_proto_file_to_framework_name)
```

AST · строки 323–324

```
324 Инициализирует — : map_(inout_proto_file_to_framework_name)
324 Пустое тело функции.
```

<a id="sym-291797"></a>

## google::protobuf::compiler::objectivec::ImportWriter::ProtoFrameworkCollector::ConsumeLine

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 326 · prototype

```
bool google::protobuf::compiler::objectivec::ImportWriter::ProtoFrameworkCollector::ConsumeLine(const StringPiece & line,std::string * out_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-291798"></a>

## google::protobuf::compiler::objectivec::ImportWriter::ParseFrameworkMappings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/objectivec/objectivec_helpers.h, строка 332 · prototype

```
void google::protobuf::compiler::objectivec::ImportWriter::ParseFrameworkMappings()
```

Реализация для этой записи пока не установлена.

<a id="sym-291799"></a>

## google::protobuf::compiler::Parser::Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 73 · prototype

```
google::protobuf::compiler::Parser::Parser()
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается Parser(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291800"></a>

## google::protobuf::compiler::Parser::~Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 74 · prototype

```
google::protobuf::compiler::Parser::~Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-291801"></a>

## google::protobuf::compiler::Parser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 78 · prototype

```
bool google::protobuf::compiler::Parser::Parse(io::Tokenizer * input,FileDescriptorProto * file)
```

Комментарий исходника

```
Parse the entire input and construct a FileDescriptorProto representing
it.  Returns true if no errors occurred, false otherwise.
```

<a id="sym-291802"></a>

## google::protobuf::compiler::Parser::RecordSourceLocationsTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 89 · function

```
void google::protobuf::compiler::Parser::RecordSourceLocationsTo(SourceLocationTable * location_table)
```

Выполняет присваивание source_location_table_ из location_table. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–91

```
90 Записывает в source_location_table_ значение location_table
```

<a id="sym-291803"></a>

## google::protobuf::compiler::Parser::RecordErrorsTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 95 · function

```
void google::protobuf::compiler::Parser::RecordErrorsTo(io::ErrorCollector * error_collector)
```

Выполняет присваивание error_collector_ из error_collector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–97

```
96 Записывает в error_collector_ значение error_collector
```

<a id="sym-291804"></a>

## google::protobuf::compiler::Parser::GetSyntaxIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 101 · function

```
const std::string & google::protobuf::compiler::Parser::GetSyntaxIdentifier()
```

Границы Ctags · строки 101–101

```
101 Возвращает syntax_identifier_
```

<a id="sym-291805"></a>

## google::protobuf::compiler::Parser::SetRequireSyntaxIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 107 · function

```
void google::protobuf::compiler::Parser::SetRequireSyntaxIdentifier(bool value)
```

Выполняет присваивание require_syntax_identifier_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–109

```
108 Записывает в require_syntax_identifier_ значение value
```

<a id="sym-291806"></a>

## google::protobuf::compiler::Parser::SetStopAfterSyntaxIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 119 · function

```
void google::protobuf::compiler::Parser::SetStopAfterSyntaxIdentifier(bool value)
```

Выполняет присваивание stop_after_syntax_identifier_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–121

```
120 Записывает в stop_after_syntax_identifier_ значение value
```

<a id="sym-291807"></a>

## google::protobuf::compiler::Parser::SkipStatement

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 138 · prototype

```
void google::protobuf::compiler::Parser::SkipStatement()
```

Комментарий исходника

```
Consume the rest of the current statement.  This consumes tokens
until it sees one of:
';'  Consumes the token and returns.
'{'  Consumes the brace then calls SkipRestOfBlock().
'}'  Returns without consuming.
EOF  Returns (can't consume).
The Parser often calls SkipStatement() after encountering a syntax
error.  This allows it to go on parsing the following lines, allowing
it to report more than just one error in the file.
```

<a id="sym-291808"></a>

## google::protobuf::compiler::Parser::SkipRestOfBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 142 · prototype

```
void google::protobuf::compiler::Parser::SkipRestOfBlock()
```

Комментарий исходника

```
Consume the rest of the current block, including nested blocks,
ending after the closing '}' is encountered and consumed, or at EOF.
```

<a id="sym-291809"></a>

## google::protobuf::compiler::Parser::AtEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 150 · prototype

```
bool google::protobuf::compiler::Parser::AtEnd()
```

Комментарий исходника

```
True if the current token is TYPE_END.
```

<a id="sym-291810"></a>

## google::protobuf::compiler::Parser::LookingAt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 153 · prototype

```
bool google::protobuf::compiler::Parser::LookingAt(const char * text)
```

Комментарий исходника

```
True if the next token matches the given text.
```

<a id="sym-291811"></a>

## google::protobuf::compiler::Parser::LookingAtType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 155 · prototype

```
bool google::protobuf::compiler::Parser::LookingAtType(io::Tokenizer::TokenType token_type)
```

Комментарий исходника

```
True if the next token is of the given type.
```

<a id="sym-291812"></a>

## google::protobuf::compiler::Parser::TryConsume

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 159 · prototype

```
bool google::protobuf::compiler::Parser::TryConsume(const char * text)
```

Комментарий исходника

```
If the next token exactly matches the text given, consume it and return
true.  Otherwise, return false without logging an error.
```

<a id="sym-291813"></a>

## google::protobuf::compiler::Parser::Consume

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 166 · prototype

```
bool google::protobuf::compiler::Parser::Consume(const char * text,const char * error)
```

Комментарий исходника

```
Consume a token with the exact text given.
```

<a id="sym-291814"></a>

## google::protobuf::compiler::Parser::Consume

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 169 · prototype

```
bool google::protobuf::compiler::Parser::Consume(const char * text)
```

Комментарий исходника

```
Same as above, but automatically generates the error "Expected \"text\".",
where "text" is the expected token text.
```

<a id="sym-291815"></a>

## google::protobuf::compiler::Parser::ConsumeIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 171 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeIdentifier(std::string * output,const char * error)
```

Комментарий исходника

```
Consume a token of type IDENTIFIER and store its text in "output".
```

<a id="sym-291816"></a>

## google::protobuf::compiler::Parser::ConsumeInteger

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 173 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeInteger(int * output,const char * error)
```

Комментарий исходника

```
Consume an integer and store its value in "output".
```

<a id="sym-291817"></a>

## google::protobuf::compiler::Parser::ConsumeSignedInteger

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 175 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeSignedInteger(int * output,const char * error)
```

Комментарий исходника

```
Consume a signed integer and store its value in "output".
```

<a id="sym-291818"></a>

## google::protobuf::compiler::Parser::ConsumeInteger64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 178 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeInteger64(uint64_t max_value,uint64_t * output,const char * error)
```

Комментарий исходника

```
Consume a 64-bit integer and store its value in "output".  If the value
is greater than max_value, an error will be reported.
```

<a id="sym-291819"></a>

## google::protobuf::compiler::Parser::ConsumeNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 182 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeNumber(double * output,const char * error)
```

Комментарий исходника

```
Consume a number and store its value in "output".  This will accept
tokens of either INTEGER or FLOAT type.
```

<a id="sym-291820"></a>

## google::protobuf::compiler::Parser::ConsumeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 184 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeString(std::string * output,const char * error)
```

Комментарий исходника

```
Consume a string literal and store its (unescaped) value in "output".
```

<a id="sym-291821"></a>

## google::protobuf::compiler::Parser::TryConsumeEndOfDeclaration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 195 · prototype

```
bool google::protobuf::compiler::Parser::TryConsumeEndOfDeclaration(const char * text,const LocationRecorder * location)
```

Комментарий исходника

```
Consume a token representing the end of the statement.  Comments between
this token and the next will be harvested for documentation.  The given
LocationRecorder should refer to the declaration that was just parsed;
it will be populated with these comments.

TODO(kenton):  The LocationRecorder is const because historically locations
have been passed around by const reference, for no particularly good
reason.  We should probably go through and change them all to mutable
pointer to make this more intuitive.
```

<a id="sym-291822"></a>

## google::protobuf::compiler::Parser::TryConsumeEndOfDeclarationFinishScope

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 197 · prototype

```
bool google::protobuf::compiler::Parser::TryConsumeEndOfDeclarationFinishScope(const char * text,const LocationRecorder * location)
```

Реализация для этой записи пока не установлена.

<a id="sym-291823"></a>

## google::protobuf::compiler::Parser::ConsumeEndOfDeclaration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 200 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeEndOfDeclaration(const char * text,const LocationRecorder * location)
```

Реализация для этой записи пока не установлена.

<a id="sym-291824"></a>

## google::protobuf::compiler::Parser::AddError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 207 · prototype

```
void google::protobuf::compiler::Parser::AddError(int line,int column,const std::string & error)
```

Комментарий исходника

```
Invokes error_collector_->AddError(), if error_collector_ is not NULL.
```

<a id="sym-291825"></a>

## google::protobuf::compiler::Parser::AddError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 211 · prototype

```
void google::protobuf::compiler::Parser::AddError(const std::string & error)
```

Комментарий исходника

```
Invokes error_collector_->AddError() with the line and column number
of the current token.
```

<a id="sym-291826"></a>

## google::protobuf::compiler::Parser::AddWarning

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 215 · prototype

```
void google::protobuf::compiler::Parser::AddWarning(const std::string & warning)
```

Комментарий исходника

```
Invokes error_collector_->AddWarning() with the line and column number
of the current token.
```

<a id="sym-291827"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 225 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(Parser * parser)
```

Комментарий исходника

```
Construct the file's "root" location.
```

<a id="sym-291828"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 232 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(const LocationRecorder & parent)
```

Комментарий исходника

```
Construct a location that represents a declaration nested within the
given parent.  E.g. a field's location is nested within the location
for a message type.  The parent's path will be copied, so you should
call AddPath() only to add the path components leading from the parent
to the child (as opposed to leading from the root to the child).
```

<a id="sym-291829"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 235 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(const LocationRecorder & parent,int path1)
```

Комментарий исходника

```
Convenience constructors that call AddPath() one or two times.
```

<a id="sym-291830"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 236 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(const LocationRecorder & parent,int path1,int path2)
```

Реализация для этой записи пока не установлена.

<a id="sym-291831"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 239 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(const LocationRecorder & parent,int path1,SourceCodeInfo * source_code_info)
```

Комментарий исходника

```
Creates a recorder that generates locations into given source code info.
```

<a id="sym-291832"></a>

## google::protobuf::compiler::Parser::LocationRecorder::~LocationRecorder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 242 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::~LocationRecorder()
```

Реализация для этой записи пока не установлена.

<a id="sym-291833"></a>

## google::protobuf::compiler::Parser::LocationRecorder::AddPath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 246 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::AddPath(int path_component)
```

Комментарий исходника

```
Add a path component.  See SourceCodeInfo.Location.path in
descriptor.proto.
```

<a id="sym-291834"></a>

## google::protobuf::compiler::Parser::LocationRecorder::StartAt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 251 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::StartAt(const io::Tokenizer::Token & token)
```

Комментарий исходника

```
By default the location is considered to start at the current token at
the time the LocationRecorder is created.  StartAt() sets the start
location to the given token instead.
```

<a id="sym-291835"></a>

## google::protobuf::compiler::Parser::LocationRecorder::StartAt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 254 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::StartAt(const LocationRecorder & other)
```

Комментарий исходника

```
Start at the same location as some other LocationRecorder.
```

<a id="sym-291836"></a>

## google::protobuf::compiler::Parser::LocationRecorder::EndAt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 259 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::EndAt(const io::Tokenizer::Token & token)
```

Комментарий исходника

```
By default the location is considered to end at the previous token at
the time the LocationRecorder is destroyed.  EndAt() sets the end
location to the given token instead.
```

<a id="sym-291837"></a>

## google::protobuf::compiler::Parser::LocationRecorder::RecordLegacyLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 265 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::RecordLegacyLocation(const Message * descriptor,DescriptorPool::ErrorCollector::ErrorLocation location)
```

Комментарий исходника

```
Records the start point of this location to the SourceLocationTable that
was passed to RecordSourceLocationsTo(), if any.  SourceLocationTable
is an older way of keeping track of source locations which is still
used in some places.
```

<a id="sym-291838"></a>

## google::protobuf::compiler::Parser::LocationRecorder::RecordLegacyImportLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 268 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::RecordLegacyImportLocation(const Message * descriptor,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-291839"></a>

## google::protobuf::compiler::Parser::LocationRecorder::CurrentPathSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 272 · prototype

```
int google::protobuf::compiler::Parser::LocationRecorder::CurrentPathSize() const
```

Комментарий исходника

```
Returns the number of path components in the recorder's current location.
```

<a id="sym-291840"></a>

## google::protobuf::compiler::Parser::LocationRecorder::AttachComments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 280 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::AttachComments(std::string * leading,std::string * trailing,std::vector<std::string> * detached_comments) const
```

Комментарий исходника

```
Attaches leading and trailing comments to the location.  The two strings
will be swapped into place, so after this is called *leading and
*trailing will be empty.

TODO(kenton):  See comment on TryConsumeEndOfDeclaration(), above, for
why this is const.
```

<a id="sym-291841"></a>

## google::protobuf::compiler::Parser::LocationRecorder::Init

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 288 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::Init(const LocationRecorder & parent,SourceCodeInfo * source_code_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-291842"></a>

## google::protobuf::compiler::Parser::ParseSyntaxIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 297 · prototype

```
bool google::protobuf::compiler::Parser::ParseSyntaxIdentifier(const LocationRecorder & parent)
```

Комментарий исходника

```
Parses the "syntax = \"proto2\";" line at the top of the file.  Returns
false if it failed to parse or if the syntax identifier was not
recognized.
```

<a id="sym-291843"></a>

## google::protobuf::compiler::Parser::ParseTopLevelStatement

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 310 · prototype

```
bool google::protobuf::compiler::Parser::ParseTopLevelStatement(FileDescriptorProto * file,const LocationRecorder & root_location)
```

Комментарий исходника

```
Parse a top-level message, enum, service, etc.
```

<a id="sym-291844"></a>

## google::protobuf::compiler::Parser::ParseMessageDefinition

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 314 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageDefinition(DescriptorProto * message,const LocationRecorder & message_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse various language high-level language construrcts.
```

<a id="sym-291845"></a>

## google::protobuf::compiler::Parser::ParseEnumDefinition

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 317 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumDefinition(EnumDescriptorProto * enum_type,const LocationRecorder & enum_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291846"></a>

## google::protobuf::compiler::Parser::ParseServiceDefinition

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 320 · prototype

```
bool google::protobuf::compiler::Parser::ParseServiceDefinition(ServiceDescriptorProto * service,const LocationRecorder & service_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291847"></a>

## google::protobuf::compiler::Parser::ParsePackage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 323 · prototype

```
bool google::protobuf::compiler::Parser::ParsePackage(FileDescriptorProto * file,const LocationRecorder & root_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291848"></a>

## google::protobuf::compiler::Parser::ParseImport

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 326 · prototype

```
bool google::protobuf::compiler::Parser::ParseImport(RepeatedPtrField<std::string> * dependency,RepeatedField<int32_t> * public_dependency,RepeatedField<int32_t> * weak_dependency,const LocationRecorder & root_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291849"></a>

## google::protobuf::compiler::Parser::ParseMessageBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 335 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageBlock(DescriptorProto * message,const LocationRecorder & message_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
These methods parse the contents of a message, enum, or service type and
add them to the given object.  They consume the entire block including
the beginning and ending brace.
```

<a id="sym-291850"></a>

## google::protobuf::compiler::Parser::ParseEnumBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 338 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumBlock(EnumDescriptorProto * enum_type,const LocationRecorder & enum_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291851"></a>

## google::protobuf::compiler::Parser::ParseServiceBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 341 · prototype

```
bool google::protobuf::compiler::Parser::ParseServiceBlock(ServiceDescriptorProto * service,const LocationRecorder & service_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291852"></a>

## google::protobuf::compiler::Parser::ParseMessageStatement

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 347 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageStatement(DescriptorProto * message,const LocationRecorder & message_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse one statement within a message, enum, or service block, including
final semicolon.
```

<a id="sym-291853"></a>

## google::protobuf::compiler::Parser::ParseEnumStatement

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 350 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumStatement(EnumDescriptorProto * message,const LocationRecorder & enum_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291854"></a>

## google::protobuf::compiler::Parser::ParseServiceStatement

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 353 · prototype

```
bool google::protobuf::compiler::Parser::ParseServiceStatement(ServiceDescriptorProto * message,const LocationRecorder & service_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291855"></a>

## google::protobuf::compiler::Parser::ParseMessageField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 365 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageField(FieldDescriptorProto * field,RepeatedPtrField<DescriptorProto> * messages,const LocationRecorder & parent_location,int location_field_number_for_nested_type,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse a field of a message.  If the field is a group, its type will be
added to "messages".

parent_location and location_field_number_for_nested_type are needed when
parsing groups -- we need to generate a nested message type within the
parent and record its location accordingly.  Since the parent could be
either a FileDescriptorProto or a DescriptorProto, we must pass in the
correct field number to use.
```

<a id="sym-291856"></a>

## google::protobuf::compiler::Parser::ParseMessageFieldNoLabel

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 374 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageFieldNoLabel(FieldDescriptorProto * field,RepeatedPtrField<DescriptorProto> * messages,const LocationRecorder & parent_location,int location_field_number_for_nested_type,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Like ParseMessageField() but expects the label has already been filled in
by the caller.
```

<a id="sym-291857"></a>

## google::protobuf::compiler::Parser::ParseExtensions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 382 · prototype

```
bool google::protobuf::compiler::Parser::ParseExtensions(DescriptorProto * message,const LocationRecorder & extensions_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse an "extensions" declaration.
```

<a id="sym-291858"></a>

## google::protobuf::compiler::Parser::ParseReserved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 387 · prototype

```
bool google::protobuf::compiler::Parser::ParseReserved(DescriptorProto * message,const LocationRecorder & message_location)
```

Комментарий исходника

```
Parse a "reserved" declaration.
```

<a id="sym-291859"></a>

## google::protobuf::compiler::Parser::ParseReservedNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 389 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedNames(DescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-291860"></a>

## google::protobuf::compiler::Parser::ParseReservedNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 391 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedNumbers(DescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-291861"></a>

## google::protobuf::compiler::Parser::ParseReserved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 393 · prototype

```
bool google::protobuf::compiler::Parser::ParseReserved(EnumDescriptorProto * message,const LocationRecorder & message_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-291862"></a>

## google::protobuf::compiler::Parser::ParseReservedNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 395 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedNames(EnumDescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-291863"></a>

## google::protobuf::compiler::Parser::ParseReservedNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 397 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedNumbers(EnumDescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-291864"></a>

## google::protobuf::compiler::Parser::ParseExtend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 402 · prototype

```
bool google::protobuf::compiler::Parser::ParseExtend(RepeatedPtrField<FieldDescriptorProto> * extensions,RepeatedPtrField<DescriptorProto> * messages,const LocationRecorder & parent_location,int location_field_number_for_nested_type,const LocationRecorder & extend_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse an "extend" declaration.  (See also comments for
ParseMessageField().)
```

<a id="sym-291865"></a>

## google::protobuf::compiler::Parser::ParseOneof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 412 · prototype

```
bool google::protobuf::compiler::Parser::ParseOneof(OneofDescriptorProto * oneof_decl,DescriptorProto * containing_type,int oneof_index,const LocationRecorder & oneof_location,const LocationRecorder & containing_type_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse a "oneof" declaration.  The caller is responsible for setting
oneof_decl->label() since it will have had to parse the label before it
knew it was parsing a oneof.
```

<a id="sym-291866"></a>

## google::protobuf::compiler::Parser::ParseEnumConstant

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 419 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumConstant(EnumValueDescriptorProto * enum_value,const LocationRecorder & enum_value_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse a single enum value within an enum block.
```

<a id="sym-291867"></a>

## google::protobuf::compiler::Parser::ParseEnumConstantOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 425 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumConstantOptions(EnumValueDescriptorProto * value,const LocationRecorder & enum_value_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse enum constant options, i.e. the list in square brackets at the end
of the enum constant value definition.
```

<a id="sym-291868"></a>

## google::protobuf::compiler::Parser::ParseServiceMethod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 430 · prototype

```
bool google::protobuf::compiler::Parser::ParseServiceMethod(MethodDescriptorProto * method,const LocationRecorder & method_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse a single method within a service definition.
```

<a id="sym-291869"></a>

## google::protobuf::compiler::Parser::ParseMethodOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 435 · prototype

```
bool google::protobuf::compiler::Parser::ParseMethodOptions(const LocationRecorder & parent_location,const FileDescriptorProto * containing_file,const int optionsFieldNumber,Message * mutable_options)
```

Комментарий исходника

```
Parse options of a single method or stream.
```

<a id="sym-291870"></a>

## google::protobuf::compiler::Parser::ParseLabel

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 442 · prototype

```
bool google::protobuf::compiler::Parser::ParseLabel(FieldDescriptorProto::Label * label,const LocationRecorder & field_location)
```

Комментарий исходника

```
Parse "required", "optional", or "repeated" and fill in "label"
with the value. Returns true if such a label is consumed.
```

<a id="sym-291871"></a>

## google::protobuf::compiler::Parser::ParseType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 447 · prototype

```
bool google::protobuf::compiler::Parser::ParseType(FieldDescriptorProto::Type * type,std::string * type_name)
```

Комментарий исходника

```
Parse a type name and fill in "type" (if it is a primitive) or
"type_name" (if it is not) with the type parsed.
```

<a id="sym-291872"></a>

## google::protobuf::compiler::Parser::ParseUserDefinedType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 450 · prototype

```
bool google::protobuf::compiler::Parser::ParseUserDefinedType(std::string * type_name)
```

Комментарий исходника

```
Parse a user-defined type and fill in "type_name" with the name.
If a primitive type is named, it is treated as an error.
```

<a id="sym-291873"></a>

## google::protobuf::compiler::Parser::ParseFieldOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 454 · prototype

```
bool google::protobuf::compiler::Parser::ParseFieldOptions(FieldDescriptorProto * field,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parses field options, i.e. the stuff in square brackets at the end
of a field definition.  Also parses default value.
```

<a id="sym-291874"></a>

## google::protobuf::compiler::Parser::ParseDefaultAssignment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 460 · prototype

```
bool google::protobuf::compiler::Parser::ParseDefaultAssignment(FieldDescriptorProto * field,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse the "default" option.  This needs special handling because its
type is the field's type.
```

<a id="sym-291875"></a>

## google::protobuf::compiler::Parser::ParseJsonName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 464 · prototype

```
bool google::protobuf::compiler::Parser::ParseJsonName(FieldDescriptorProto * field,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-291876"></a>

## google::protobuf::compiler::Parser::ParseOption

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 476 · prototype

```
bool google::protobuf::compiler::Parser::ParseOption(Message * options,const LocationRecorder & options_location,const FileDescriptorProto * containing_file,OptionStyle style)
```

Комментарий исходника

```
Parse a single option name/value pair, e.g. "ctype = CORD".  The name
identifies a field of the given Message, and the value of that field
is set to the parsed value.
```

<a id="sym-291877"></a>

## google::protobuf::compiler::Parser::ParseOptionNamePart

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 484 · prototype

```
bool google::protobuf::compiler::Parser::ParseOptionNamePart(UninterpretedOption * uninterpreted_option,const LocationRecorder & part_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parses a single part of a multipart option name. A multipart name consists
of names separated by dots. Each name is either an identifier or a series
of identifiers separated by dots and enclosed in parentheses. E.g.,
"foo.(bar.baz).qux".
```

<a id="sym-291878"></a>

## google::protobuf::compiler::Parser::ParseUninterpretedBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 498 · prototype

```
bool google::protobuf::compiler::Parser::ParseUninterpretedBlock(std::string * value)
```

Комментарий исходника

```
Parses a string surrounded by balanced braces.  Strips off the outer
braces and stores the enclosed string in *value.
E.g.,
{ foo }                     *value gets 'foo'
{ foo { bar: box } }        *value gets 'foo { bar: box }'
{}                          *value gets ''

REQUIRES: LookingAt("{")
When finished successfully, we are looking at the first token past
the ending brace.
```

<a id="sym-291879"></a>

## google::protobuf::compiler::Parser::MapField::MapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 510 · function

```
google::protobuf::compiler::Parser::MapField::MapField()
```

AST · строки 510–510

```
510 Инициализирует — : is_map_field(false)
510 Пустое тело функции.
```

<a id="sym-291880"></a>

## google::protobuf::compiler::Parser::GenerateMapEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 513 · prototype

```
void google::protobuf::compiler::Parser::GenerateMapEntry(const MapField & map_field,FieldDescriptorProto * field,RepeatedPtrField<DescriptorProto> * messages)
```

Комментарий исходника

```
Desugar the map syntax to generate a nested map entry message.
```

<a id="sym-291881"></a>

## google::protobuf::compiler::Parser::DefaultToOptionalFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 517 · function

```
bool google::protobuf::compiler::Parser::DefaultToOptionalFields() const
```

AST · строки 517–519

```
518 Возвращает syntax_identifier_ == "proto3"
```

<a id="sym-291882"></a>

## google::protobuf::compiler::Parser::ValidateEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 521 · prototype

```
bool google::protobuf::compiler::Parser::ValidateEnum(const EnumDescriptorProto * proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-291883"></a>

## google::protobuf::compiler::Parser::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 545 · prototype

```
google::protobuf::compiler::Parser::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Parser)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-291884"></a>

## google::protobuf::compiler::SourceLocationTable::SourceLocationTable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 558 · prototype

```
google::protobuf::compiler::SourceLocationTable::SourceLocationTable()
```

Вхождение вызова · строки 558–558

```
558 В теле другой функции вызывается SourceLocationTable(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-291885"></a>

## google::protobuf::compiler::SourceLocationTable::~SourceLocationTable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 559 · prototype

```
google::protobuf::compiler::SourceLocationTable::~SourceLocationTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-291886"></a>

## google::protobuf::compiler::SourceLocationTable::Find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 566 · prototype

```
bool google::protobuf::compiler::SourceLocationTable::Find(const Message * descriptor,DescriptorPool::ErrorCollector::ErrorLocation location,int * line,int * column) const
```

Комментарий исходника

```
Finds the precise location of the given error and fills in *line and
*column with the line and column numbers.  If not found, sets *line to
-1 and *column to 0 (since line = -1 is used to mean "error has no exact
location" in the ErrorCollector interface).  Returns true if found, false
otherwise.
```

<a id="sym-291887"></a>

## google::protobuf::compiler::SourceLocationTable::FindImport

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 569 · prototype

```
bool google::protobuf::compiler::SourceLocationTable::FindImport(const Message * descriptor,const std::string & name,int * line,int * column) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291888"></a>

## google::protobuf::compiler::SourceLocationTable::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 573 · prototype

```
void google::protobuf::compiler::SourceLocationTable::Add(const Message * descriptor,DescriptorPool::ErrorCollector::ErrorLocation location,int line,int column)
```

Комментарий исходника

```
Adds a location to the table.
```

<a id="sym-291889"></a>

## google::protobuf::compiler::SourceLocationTable::AddImport

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 576 · prototype

```
void google::protobuf::compiler::SourceLocationTable::AddImport(const Message * descriptor,const std::string & name,int line,int column)
```

Реализация для этой записи пока не установлена.

<a id="sym-291890"></a>

## google::protobuf::compiler::SourceLocationTable::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/parser.h, строка 580 · prototype

```
void google::protobuf::compiler::SourceLocationTable::Clear()
```

Комментарий исходника

```
Clears the contents of the table.
```

<a id="sym-291891"></a>

## google::protobuf::compiler::php::Generator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/php/php_generator.h, строка 50 · prototype

```
bool google::protobuf::compiler::php::Generator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291892"></a>

## google::protobuf::compiler::php::Generator::GenerateAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/php/php_generator.h, строка 56 · prototype

```
bool google::protobuf::compiler::php::Generator::GenerateAll(const std::vector<const FileDescriptor * > & files,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291893"></a>

## google::protobuf::compiler::php::Generator::GetSupportedFeatures

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/php/php_generator.h, строка 61 · function

```
uint64_t google::protobuf::compiler::php::Generator::GetSupportedFeatures() const
```

AST · строки 61–63

```
62 Возвращает FEATURE_PROTO3_OPTIONAL
```

<a id="sym-291894"></a>

## google::protobuf::compiler::php::Generator::Generate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/php/php_generator.h, строка 66 · prototype

```
bool google::protobuf::compiler::php::Generator::Generate(const FileDescriptor * file,const Options & options,GeneratorContext * generator_context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291895"></a>

## google::protobuf::compiler::php::GeneratedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/php/php_generator.h, строка 76 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::GeneratedClassName(const Descriptor * desc)
```

Комментарий исходника

```
To skip reserved keywords in php, some generated classname are prefixed.
Other code generators may need following API to figure out the actual
classname.
```

<a id="sym-291896"></a>

## google::protobuf::compiler::php::GeneratedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/php/php_generator.h, строка 77 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::GeneratedClassName(const EnumDescriptor * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-291897"></a>

## google::protobuf::compiler::php::GeneratedClassName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/php/php_generator.h, строка 78 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::GeneratedClassName(const ServiceDescriptor * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-291898"></a>

## google::protobuf::compiler::php::IsWrapperType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/php/php_generator.h, строка 80 · function

```
bool google::protobuf::compiler::php::IsWrapperType(const FieldDescriptor * descriptor)
```

AST · строки 80–83

```
81 Возвращает descriptor->cpp_type() == FieldDescriptor::CPPTYPE_MESSAGE && descriptor->message_type()->file()->name() == "google/protobuf/wrappers.proto"
```

<a id="sym-291899"></a>

## google::protobuf::compiler::PluginMain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.h, строка 79 · prototype

```
PROTOC_EXPORT int google::protobuf::compiler::PluginMain(int argc,char * argv[],const CodeGenerator * generator)
```

Комментарий исходника

```
Implements main() for a protoc plugin exposing the given code generator.
```

<a id="sym-291900"></a>

## google::protobuf::compiler::GenerateCode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.h, строка 86 · prototype

```
bool google::protobuf::compiler::GenerateCode(const CodeGeneratorRequest & request,const CodeGenerator & generator,CodeGeneratorResponse * response,std::string * error_msg)
```

Комментарий исходника

```
Generates code using the given code generator. Returns true if the code
generation is successful. If the code generation fails, error_msg may be
populated to describe the failure cause.
```

<a id="sym-291901"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 72 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOC_EXPORT::PROTOBUF_NAMESPACE_ID::compiler::CodeGeneratorRequest * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-291902"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 73 · prototype

```
PROTOC_EXPORT::PROTOBUF_NAMESPACE_ID::compiler::CodeGeneratorResponse * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-291903"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 74 · prototype

```
PROTOC_EXPORT::PROTOBUF_NAMESPACE_ID::compiler::CodeGeneratorResponse_File * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-291904"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 75 · prototype

```
PROTOC_EXPORT::PROTOBUF_NAMESPACE_ID::compiler::Version * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-291905"></a>

## compiler::CodeGeneratorResponse_Feature_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 84 · prototype

```
PROTOC_EXPORT bool compiler::CodeGeneratorResponse_Feature_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-291906"></a>

## compiler::CodeGeneratorResponse_Feature_descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 89 · prototype

```
PROTOC_EXPORT const::PROTOBUF_NAMESPACE_ID::EnumDescriptor * compiler::CodeGeneratorResponse_Feature_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-291907"></a>

## compiler::CodeGeneratorResponse_Feature_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 91 · function

```
const std::string & compiler::CodeGeneratorResponse_Feature_Name(T enum_t_value)
```

Границы Ctags · строки 91–97

```
92 Операция — static_assert(::std::is_same<T, CodeGeneratorResponse_Feature>::value || ::std::is_integral<T>::value, "Incorrect type passed to function CodeGeneratorResponse_Feature_Name.");
95 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::NameOfEnum( CodeGeneratorResponse_Feature_descriptor(), enum_t_value)
```

<a id="sym-291908"></a>

## compiler::CodeGeneratorResponse_Feature_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 98 · function

```
bool compiler::CodeGeneratorResponse_Feature_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,CodeGeneratorResponse_Feature * value)
```

AST · строки 98–102

```
100 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::ParseNamedEnum<CodeGeneratorResponse_Feature>( CodeGeneratorResponse_Feature_descriptor(), name, value)
```

<a id="sym-291909"></a>

## compiler::Version::Version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 108 · function

```
compiler::Version::Version()
```

AST · строки 108–108

```
108 Инициализирует — : Version(nullptr)
108 Пустое тело функции.
```

<a id="sym-291910"></a>

## compiler::Version::Version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 110 · prototype

```
PROTOBUF_CONSTEXPR compiler::Version::Version(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-291911"></a>

## compiler::Version::Version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 112 · prototype

```
compiler::Version::Version(const Version & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-291912"></a>

## compiler::Version::Version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 113 · function

```
compiler::Version::Version(Version && from)
```

AST · строки 113–116

```
114 Инициализирует — : Version()
115 Записывает в *this значение ::std::move(from)
```

<a id="sym-291913"></a>

## compiler::Version::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 118 · function

```
Version & compiler::Version::operator =(const Version & from)
```

Границы Ctags · строки 118–121

```
119 Вызывает CopyFrom(from)
120 Возвращает *this
```

<a id="sym-291914"></a>

## compiler::Version::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 122 · function

```
Version & compiler::Version::operator =(Version && from)
```

Границы Ctags с фрагментами · строки 122–134

```
123 Если (this == &from)
123   Возвращает *this
124 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
129   Вызывает InternalSwap(&from)
130 Иначе
131   Вызывает CopyFrom(from)
133 Возвращает *this
```

<a id="sym-291915"></a>

## compiler::Version::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 136 · function

```
const::PROTOBUF_NAMESPACE_ID::UnknownFieldSet & compiler::Version::unknown_fields() const
```

Границы Ctags · строки 136–138

```
137 Возвращает _internal_metadata_.unknown_fields<::PROTOBUF_NAMESPACE_ID::UnknownFieldSet>(::PROTOBUF_NAMESPACE_ID::UnknownFieldSet::default_instance)
```

<a id="sym-291916"></a>

## compiler::Version::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 139 · function

```
::PROTOBUF_NAMESPACE_ID::UnknownFieldSet * compiler::Version::mutable_unknown_fields()
```

AST · строки 139–141

```
140 Возвращает _internal_metadata_.mutable_unknown_fields<::PROTOBUF_NAMESPACE_ID::UnknownFieldSet>()
```

<a id="sym-291917"></a>

## compiler::Version::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 143 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * compiler::Version::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–145

```
144 Возвращает GetDescriptor()
```

<a id="sym-291918"></a>

## compiler::Version::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 146 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * compiler::Version::GetDescriptor()
```

AST · строки 146–148

```
147 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-291919"></a>

## compiler::Version::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 149 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * compiler::Version::GetReflection()
```

AST · строки 149–151

```
150 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-291920"></a>

## compiler::Version::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 152 · function

```
const Version & compiler::Version::default_instance()
```

Границы Ctags · строки 152–154

```
153 Возвращает *internal_default_instance()
```

<a id="sym-291921"></a>

## compiler::Version::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 155 · function

```
const Version * compiler::Version::internal_default_instance()
```

AST · строки 155–158

```
156 Возвращает reinterpret_cast<const Version*>( &_Version_default_instance_)
```

<a id="sym-291922"></a>

## compiler::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 162 · function

```
void compiler::swap(Version & a,Version & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 162–164

```
163 Вызывает a.Swap(&b)
```

<a id="sym-291923"></a>

## compiler::Version::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 165 · function

```
void compiler::Version::Swap(Version * other)
```

Текст тела в диапазоне Ctags · строки 165–177

```
166 Условие в исходнике — if (other == this) return;
167 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
168 Условие в исходнике — if (GetOwningArena() != nullptr &&
169 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
170 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
171 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
172 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
173 Строка реализации — InternalSwap(other);
174 Строка реализации — } else {
175 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-291924"></a>

## compiler::Version::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 178 · function

```
void compiler::Version::UnsafeArenaSwap(Version * other)
```

AST · строки 178–182

```
179 Если (other == this)
179   Завершает вызов без значения
180 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
181 Вызывает InternalSwap(other)
```

<a id="sym-291925"></a>

## compiler::Version::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 186 · function

```
Version * compiler::Version::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 186–188

```
187 Возвращает CreateMaybeMessage<Version>(arena)
```

<a id="sym-291926"></a>

## compiler::Version::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 190 · prototype

```
void compiler::Version::CopyFrom(const Version & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-0292.md#sym-291913) · [строка 131](symbols-0292.md#sym-291914)

<a id="sym-291927"></a>

## compiler::Version::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 192 · prototype

```
void compiler::Version::MergeFrom(const Version & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-291928"></a>

## compiler::Version::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 194 · prototype

```
void compiler::Version::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-291929"></a>

## compiler::Version::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 196 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void compiler::Version::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-291930"></a>

## compiler::Version::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 197 · prototype

```
bool compiler::Version::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291931"></a>

## compiler::Version::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 199 · prototype

```
size_t compiler::Version::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291932"></a>

## compiler::Version::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 200 · prototype

```
const char * compiler::Version::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-291933"></a>

## compiler::Version::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 201 · prototype

```
uint8_t * compiler::Version::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291934"></a>

## compiler::Version::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 203 · function

```
int compiler::Version::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает _cached_size_.Get()
```

<a id="sym-291935"></a>

## compiler::Version::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 206 · prototype

```
void compiler::Version::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-291936"></a>

## compiler::Version::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 207 · prototype

```
void compiler::Version::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-291937"></a>

## compiler::Version::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 208 · prototype

```
void compiler::Version::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-291938"></a>

## compiler::Version::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 209 · prototype

```
void compiler::Version::InternalSwap(Version * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 129](symbols-0292.md#sym-291914) · [строка 181](symbols-0292.md#sym-291924)

<a id="sym-291939"></a>

## compiler::Version::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 213 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece compiler::Version::FullMessageName()
```

AST · строки 213–215

```
214 Возвращает "google.protobuf.compiler.Version"
```

<a id="sym-291940"></a>

## compiler::Version::Version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 217 · prototype

```
compiler::Version::Version(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-291941"></a>

## compiler::Version::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 222 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * compiler::Version::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291942"></a>

## compiler::Version::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 224 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata compiler::Version::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291943"></a>

## compiler::Version::has_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 237 · prototype

```
bool compiler::Version::has_suffix() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292225)

Комментарий исходника

```
optional string suffix = 4;
```

<a id="sym-291944"></a>

## compiler::Version::_internal_has_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 239 · prototype

```
bool compiler::Version::_internal_has_suffix() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292224)

<a id="sym-291945"></a>

## compiler::Version::clear_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 241 · prototype

```
void compiler::Version::clear_suffix()
```

[Разбор связанной реализации](symbols-0293.md#sym-292226)

<a id="sym-291946"></a>

## compiler::Version::suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 242 · prototype

```
const std::string & compiler::Version::suffix() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292227)

<a id="sym-291947"></a>

## compiler::Version::set_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 244 · prototype

```
void compiler::Version::set_suffix(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-291948"></a>

## compiler::Version::mutable_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 245 · prototype

```
std::string * compiler::Version::mutable_suffix()
```

[Разбор связанной реализации](symbols-0293.md#sym-292229)

<a id="sym-291949"></a>

## compiler::Version::release_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 246 · prototype

```
PROTOBUF_NODISCARD std::string * compiler::Version::release_suffix()
```

Реализация для этой записи пока не установлена.

<a id="sym-291950"></a>

## compiler::Version::set_allocated_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 247 · prototype

```
void compiler::Version::set_allocated_suffix(std::string * suffix)
```

[Разбор связанной реализации](symbols-0293.md#sym-292234)

<a id="sym-291951"></a>

## compiler::Version::_internal_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 249 · prototype

```
const std::string & compiler::Version::_internal_suffix() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292230)

<a id="sym-291952"></a>

## compiler::Version::_internal_set_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 250 · prototype

```
PROTOBUF_ALWAYS_INLINE void compiler::Version::_internal_set_suffix(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-291953"></a>

## compiler::Version::_internal_mutable_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 251 · prototype

```
std::string * compiler::Version::_internal_mutable_suffix()
```

[Разбор связанной реализации](symbols-0293.md#sym-292232)

<a id="sym-291954"></a>

## compiler::Version::has_major

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 255 · prototype

```
bool compiler::Version::has_major() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292204)

Комментарий исходника

```
optional int32 major = 1;
```

<a id="sym-291955"></a>

## compiler::Version::_internal_has_major

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 257 · prototype

```
bool compiler::Version::_internal_has_major() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292203)

<a id="sym-291956"></a>

## compiler::Version::clear_major

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 259 · prototype

```
void compiler::Version::clear_major()
```

[Разбор связанной реализации](symbols-0293.md#sym-292205)

<a id="sym-291957"></a>

## compiler::Version::major

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 260 · prototype

```
int32_t compiler::Version::major() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292207)

<a id="sym-291958"></a>

## compiler::Version::set_major

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 261 · prototype

```
void compiler::Version::set_major(int32_t value)
```

[Разбор связанной реализации](symbols-0293.md#sym-292209)

<a id="sym-291959"></a>

## compiler::Version::_internal_major

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 263 · prototype

```
int32_t compiler::Version::_internal_major() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292206)

<a id="sym-291960"></a>

## compiler::Version::_internal_set_major

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 264 · prototype

```
void compiler::Version::_internal_set_major(int32_t value)
```

[Разбор связанной реализации](symbols-0293.md#sym-292208)

<a id="sym-291961"></a>

## compiler::Version::has_minor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 268 · prototype

```
bool compiler::Version::has_minor() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292211)

Комментарий исходника

```
optional int32 minor = 2;
```

<a id="sym-291962"></a>

## compiler::Version::_internal_has_minor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 270 · prototype

```
bool compiler::Version::_internal_has_minor() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292210)

<a id="sym-291963"></a>

## compiler::Version::clear_minor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 272 · prototype

```
void compiler::Version::clear_minor()
```

[Разбор связанной реализации](symbols-0293.md#sym-292212)

<a id="sym-291964"></a>

## compiler::Version::minor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 273 · prototype

```
int32_t compiler::Version::minor() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292214)

<a id="sym-291965"></a>

## compiler::Version::set_minor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 274 · prototype

```
void compiler::Version::set_minor(int32_t value)
```

[Разбор связанной реализации](symbols-0293.md#sym-292216)

<a id="sym-291966"></a>

## compiler::Version::_internal_minor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 276 · prototype

```
int32_t compiler::Version::_internal_minor() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292213)

<a id="sym-291967"></a>

## compiler::Version::_internal_set_minor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 277 · prototype

```
void compiler::Version::_internal_set_minor(int32_t value)
```

[Разбор связанной реализации](symbols-0293.md#sym-292215)

<a id="sym-291968"></a>

## compiler::Version::has_patch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 281 · prototype

```
bool compiler::Version::has_patch() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292218)

Комментарий исходника

```
optional int32 patch = 3;
```

<a id="sym-291969"></a>

## compiler::Version::_internal_has_patch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 283 · prototype

```
bool compiler::Version::_internal_has_patch() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292217)

<a id="sym-291970"></a>

## compiler::Version::clear_patch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 285 · prototype

```
void compiler::Version::clear_patch()
```

[Разбор связанной реализации](symbols-0293.md#sym-292219)

<a id="sym-291971"></a>

## compiler::Version::patch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 286 · prototype

```
int32_t compiler::Version::patch() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292221)

<a id="sym-291972"></a>

## compiler::Version::set_patch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 287 · prototype

```
void compiler::Version::set_patch(int32_t value)
```

[Разбор связанной реализации](symbols-0293.md#sym-292223)

<a id="sym-291973"></a>

## compiler::Version::_internal_patch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 289 · prototype

```
int32_t compiler::Version::_internal_patch() const
```

[Разбор связанной реализации](symbols-0293.md#sym-292220)

<a id="sym-291974"></a>

## compiler::Version::_internal_set_patch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 290 · prototype

```
void compiler::Version::_internal_set_patch(int32_t value)
```

[Разбор связанной реализации](symbols-0293.md#sym-292222)

<a id="sym-291975"></a>

## compiler::CodeGeneratorRequest::CodeGeneratorRequest

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 313 · function

```
compiler::CodeGeneratorRequest::CodeGeneratorRequest()
```

AST · строки 313–313

```
313 Инициализирует — : CodeGeneratorRequest(nullptr)
313 Пустое тело функции.
```

<a id="sym-291976"></a>

## compiler::CodeGeneratorRequest::CodeGeneratorRequest

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 315 · prototype

```
PROTOBUF_CONSTEXPR compiler::CodeGeneratorRequest::CodeGeneratorRequest(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-291977"></a>

## compiler::CodeGeneratorRequest::CodeGeneratorRequest

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 317 · prototype

```
compiler::CodeGeneratorRequest::CodeGeneratorRequest(const CodeGeneratorRequest & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-291978"></a>

## compiler::CodeGeneratorRequest::CodeGeneratorRequest

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 318 · function

```
compiler::CodeGeneratorRequest::CodeGeneratorRequest(CodeGeneratorRequest && from)
```

AST · строки 318–321

```
319 Инициализирует — : CodeGeneratorRequest()
320 Записывает в *this значение ::std::move(from)
```

<a id="sym-291979"></a>

## compiler::CodeGeneratorRequest::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 323 · function

```
CodeGeneratorRequest & compiler::CodeGeneratorRequest::operator =(const CodeGeneratorRequest & from)
```

Границы Ctags · строки 323–326

```
324 Вызывает CopyFrom(from)
325 Возвращает *this
```

<a id="sym-291980"></a>

## compiler::CodeGeneratorRequest::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 327 · function

```
CodeGeneratorRequest & compiler::CodeGeneratorRequest::operator =(CodeGeneratorRequest && from)
```

Границы Ctags с фрагментами · строки 327–339

```
328 Если (this == &from)
328   Возвращает *this
329 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
334   Вызывает InternalSwap(&from)
335 Иначе
336   Вызывает CopyFrom(from)
338 Возвращает *this
```

<a id="sym-291981"></a>

## compiler::CodeGeneratorRequest::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 341 · function

```
const::PROTOBUF_NAMESPACE_ID::UnknownFieldSet & compiler::CodeGeneratorRequest::unknown_fields() const
```

Границы Ctags · строки 341–343

```
342 Возвращает _internal_metadata_.unknown_fields<::PROTOBUF_NAMESPACE_ID::UnknownFieldSet>(::PROTOBUF_NAMESPACE_ID::UnknownFieldSet::default_instance)
```

<a id="sym-291982"></a>

## compiler::CodeGeneratorRequest::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 344 · function

```
::PROTOBUF_NAMESPACE_ID::UnknownFieldSet * compiler::CodeGeneratorRequest::mutable_unknown_fields()
```

AST · строки 344–346

```
345 Возвращает _internal_metadata_.mutable_unknown_fields<::PROTOBUF_NAMESPACE_ID::UnknownFieldSet>()
```

<a id="sym-291983"></a>

## compiler::CodeGeneratorRequest::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 348 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * compiler::CodeGeneratorRequest::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–350

```
349 Возвращает GetDescriptor()
```

<a id="sym-291984"></a>

## compiler::CodeGeneratorRequest::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 351 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * compiler::CodeGeneratorRequest::GetDescriptor()
```

AST · строки 351–353

```
352 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-291985"></a>

## compiler::CodeGeneratorRequest::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 354 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * compiler::CodeGeneratorRequest::GetReflection()
```

AST · строки 354–356

```
355 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-291986"></a>

## compiler::CodeGeneratorRequest::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 357 · function

```
const CodeGeneratorRequest & compiler::CodeGeneratorRequest::default_instance()
```

Границы Ctags · строки 357–359

```
358 Возвращает *internal_default_instance()
```

<a id="sym-291987"></a>

## compiler::CodeGeneratorRequest::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 360 · function

```
const CodeGeneratorRequest * compiler::CodeGeneratorRequest::internal_default_instance()
```

AST · строки 360–363

```
361 Возвращает reinterpret_cast<const CodeGeneratorRequest*>( &_CodeGeneratorRequest_default_instance_)
```

<a id="sym-291988"></a>

## compiler::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 367 · function

```
void compiler::swap(CodeGeneratorRequest & a,CodeGeneratorRequest & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 367–369

```
368 Вызывает a.Swap(&b)
```

<a id="sym-291989"></a>

## compiler::CodeGeneratorRequest::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 370 · function

```
void compiler::CodeGeneratorRequest::Swap(CodeGeneratorRequest * other)
```

Текст тела в диапазоне Ctags · строки 370–382

```
371 Условие в исходнике — if (other == this) return;
372 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
373 Условие в исходнике — if (GetOwningArena() != nullptr &&
374 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
375 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
376 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
377 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
378 Строка реализации — InternalSwap(other);
379 Строка реализации — } else {
380 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-291990"></a>

## compiler::CodeGeneratorRequest::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 383 · function

```
void compiler::CodeGeneratorRequest::UnsafeArenaSwap(CodeGeneratorRequest * other)
```

AST · строки 383–387

```
384 Если (other == this)
384   Завершает вызов без значения
385 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
386 Вызывает InternalSwap(other)
```

<a id="sym-291991"></a>

## compiler::CodeGeneratorRequest::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 391 · function

```
CodeGeneratorRequest * compiler::CodeGeneratorRequest::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 391–393

```
392 Возвращает CreateMaybeMessage<CodeGeneratorRequest>(arena)
```

<a id="sym-291992"></a>

## compiler::CodeGeneratorRequest::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 395 · prototype

```
void compiler::CodeGeneratorRequest::CopyFrom(const CodeGeneratorRequest & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 324](symbols-0292.md#sym-291979) · [строка 336](symbols-0292.md#sym-291980)

<a id="sym-291993"></a>

## compiler::CodeGeneratorRequest::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 397 · prototype

```
void compiler::CodeGeneratorRequest::MergeFrom(const CodeGeneratorRequest & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-291994"></a>

## compiler::CodeGeneratorRequest::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 399 · prototype

```
void compiler::CodeGeneratorRequest::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-291995"></a>

## compiler::CodeGeneratorRequest::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 401 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void compiler::CodeGeneratorRequest::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-291996"></a>

## compiler::CodeGeneratorRequest::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 402 · prototype

```
bool compiler::CodeGeneratorRequest::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291997"></a>

## compiler::CodeGeneratorRequest::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 404 · prototype

```
size_t compiler::CodeGeneratorRequest::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-291998"></a>

## compiler::CodeGeneratorRequest::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 405 · prototype

```
const char * compiler::CodeGeneratorRequest::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-291999"></a>

## compiler::CodeGeneratorRequest::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 406 · prototype

```
uint8_t * compiler::CodeGeneratorRequest::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-292000"></a>

## compiler::CodeGeneratorRequest::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/compiler/plugin.pb.h, строка 408 · function

```
int compiler::CodeGeneratorRequest::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает _cached_size_.Get()
```

