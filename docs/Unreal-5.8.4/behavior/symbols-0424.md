# Записи 423001–424000

[По модулям](README.md) · [Предыдущий том](symbols-0423.md) · [Следующий том](symbols-0425.md)

<a id="sym-423001"></a>

## draco::TrsMatrix::Scale

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 83 · function

```
StatusOr<const Eigen::Vector3d> draco::TrsMatrix::Scale() const
```

AST · строки 83–88

```
84 Если (!scale_set_)
85   Возвращает Status(Status::DRACO_ERROR, "Scale is not set.")
87 Возвращает scale_
```

<a id="sym-423002"></a>

## draco::TrsMatrix::IsMatrixIdentity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 92 · prototype

```
bool draco::TrsMatrix::IsMatrixIdentity() const
```

Комментарий исходника

```
Returns true if the matrix is not set or if matrix is set and is equal to
identity.
```

<a id="sym-423003"></a>

## draco::TrsMatrix::IsMatrixTranslationOnly

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 96 · prototype

```
bool draco::TrsMatrix::IsMatrixTranslationOnly() const
```

Комментарий исходника

```
Returns true if matrix is set and only the translation elements may differ
from identity. Returns false if matrix is not set.
```

<a id="sym-423004"></a>

## draco::TrsMatrix::ComputeTransformationMatrix

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 100 · prototype

```
Eigen::Matrix4d draco::TrsMatrix::ComputeTransformationMatrix() const
```

Комментарий исходника

```
Returns transformation matrix if it has been set. Otherwise, computes
transformation matrix from TRS vectors and returns it.
```

<a id="sym-423005"></a>

## draco::TrsMatrix::TransformSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 104 · function

```
bool draco::TrsMatrix::TransformSet() const
```

AST · строки 104–106

```
105 Возвращает matrix_set_ || translation_set_ || rotation_set_ || scale_set_
```

<a id="sym-423006"></a>

## draco::TrsMatrix::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 108 · prototype

```
bool draco::TrsMatrix::operator ==(const TrsMatrix & trs_matrix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-423007"></a>

## draco::SourceImage::SourceImage

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 35 · function

```
draco::SourceImage::SourceImage()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-423008"></a>

## draco::SourceImage::SourceImage

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 38 · prototype

```
draco::SourceImage::SourceImage(const SourceImage &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-423009"></a>

## draco::SourceImage::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 39 · prototype

```
SourceImage & draco::SourceImage::operator =(const SourceImage &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-423010"></a>

## draco::SourceImage::SourceImage

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 41 · prototype

```
draco::SourceImage::SourceImage(SourceImage &&)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-423011"></a>

## draco::SourceImage::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 42 · prototype

```
SourceImage & draco::SourceImage::operator =(SourceImage &&)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-423012"></a>

## draco::SourceImage::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 44 · prototype

```
void draco::SourceImage::Copy(const SourceImage & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-423013"></a>

## draco::SourceImage::set_filename

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 47 · function

```
void draco::SourceImage::set_filename(const std::string & filename)
```

Выполняет присваивание filename_ из filename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в filename_ значение filename
```

<a id="sym-423014"></a>

## draco::SourceImage::filename

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 48 · function

```
const std::string & draco::SourceImage::filename() const
```

Границы Ctags · строки 48–48

```
48 Возвращает filename_
```

<a id="sym-423015"></a>

## draco::SourceImage::set_mime_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 50 · function

```
void draco::SourceImage::set_mime_type(const std::string & mime_type)
```

Выполняет присваивание mime_type_ из mime_type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в mime_type_ значение mime_type
```

<a id="sym-423016"></a>

## draco::SourceImage::mime_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 51 · function

```
const std::string & draco::SourceImage::mime_type() const
```

Границы Ctags · строки 51–51

```
51 Возвращает mime_type_
```

<a id="sym-423017"></a>

## draco::SourceImage::MutableEncodedData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 53 · function

```
std::vector<uint8_t> & draco::SourceImage::MutableEncodedData()
```

Границы Ctags · строки 53–53

```
53 Возвращает encoded_data_
```

<a id="sym-423018"></a>

## draco::SourceImage::encoded_data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/source_image.h, строка 54 · function

```
const std::vector<uint8_t> & draco::SourceImage::encoded_data() const
```

Границы Ctags · строки 54–54

```
54 Возвращает encoded_data_
```

<a id="sym-423019"></a>

## draco::Texture::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture.h, строка 32 · function

```
void draco::Texture::Copy(Texture & other)
```

Передаёт управление source_image_.Copy с аргументами other.source_image_. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает source_image_.Copy(other.source_image_)
```

<a id="sym-423020"></a>

## draco::Texture::set_source_image

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture.h, строка 34 · function

```
void draco::Texture::set_source_image(const SourceImage & image)
```

Передаёт управление source_image_.Copy с аргументами image. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает source_image_.Copy(image)
```

<a id="sym-423021"></a>

## draco::Texture::source_image

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture.h, строка 35 · function

```
const SourceImage & draco::Texture::source_image() const
```

Границы Ctags · строки 35–35

```
35 Возвращает source_image_
```

<a id="sym-423022"></a>

## draco::Texture::source_image

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture.h, строка 36 · function

```
SourceImage & draco::Texture::source_image()
```

Границы Ctags · строки 36–36

```
36 Возвращает source_image_
```

<a id="sym-423023"></a>

## draco::TextureLibrary::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 34 · prototype

```
void draco::TextureLibrary::Copy(const TextureLibrary & src)
```

Комментарий исходника

```
Copies textures from the source library to this library. Order of the
copied textures is preserved.
```

<a id="sym-423024"></a>

## draco::TextureLibrary::Append

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 38 · prototype

```
void draco::TextureLibrary::Append(const TextureLibrary & src)
```

Комментарий исходника

```
Appends all textures from the source library to this library. All textures
are copied over.
```

<a id="sym-423025"></a>

## draco::TextureLibrary::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 41 · prototype

```
void draco::TextureLibrary::Clear()
```

Комментарий исходника

```
Removes all textures from the library.
```

<a id="sym-423026"></a>

## draco::TextureLibrary::PushTexture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 45 · prototype

```
int draco::TextureLibrary::PushTexture(std::unique_ptr<Texture> texture)
```

Комментарий исходника

```
Pushes a new texture into the library. Returns an index of the newly
inserted texture.
```

<a id="sym-423027"></a>

## draco::TextureLibrary::NumTextures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 47 · function

```
size_t draco::TextureLibrary::NumTextures() const
```

Возвращает результат textures_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает textures_.size()
```

<a id="sym-423028"></a>

## draco::TextureLibrary::GetTexture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 49 · function

```
Texture * draco::TextureLibrary::GetTexture(int index)
```

AST · строки 49–49

```
49 Возвращает textures_[index].get()
```

<a id="sym-423029"></a>

## draco::TextureLibrary::GetTexture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 50 · function

```
const Texture * draco::TextureLibrary::GetTexture(int index) const
```

AST · строки 50–50

```
50 Возвращает textures_[index].get()
```

<a id="sym-423030"></a>

## draco::TextureLibrary::ComputeTextureToIndexMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 53 · prototype

```
std::unordered_map<const Texture *,int> draco::TextureLibrary::ComputeTextureToIndexMap() const
```

Комментарий исходника

```
Returns a map from texture pointer to texture index for all textures.
```

<a id="sym-423031"></a>

## draco::TextureLibrary::RemoveTexture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_library.h, строка 58 · prototype

```
std::unique_ptr<Texture> draco::TextureLibrary::RemoveTexture(int index)
```

Комментарий исходника

```
Removes and returns a texture from the library. The returned texture can be
either used by the caller or ignored in which case it would be
automatically deleted.
```

<a id="sym-423032"></a>

## draco::TextureMap::WrappingMode::WrappingMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 88 · function

```
draco::TextureMap::WrappingMode::WrappingMode(AxisWrappingMode mode)
```

AST · строки 88–88

```
88 Инициализирует — : WrappingMode(mode, mode)
88 Пустое тело функции.
```

<a id="sym-423033"></a>

## draco::TextureMap::WrappingMode::WrappingMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 89 · function

```
draco::TextureMap::WrappingMode::WrappingMode(AxisWrappingMode s,AxisWrappingMode t)
```

AST · строки 89–89

```
89 Инициализирует — : s(s), t(t)
89 Пустое тело функции.
```

<a id="sym-423034"></a>

## draco::TextureMap::TextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 106 · prototype

```
draco::TextureMap::TextureMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-423035"></a>

## draco::TextureMap::TextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 107 · prototype

```
draco::TextureMap::TextureMap(TextureMap &&)
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423036"></a>

## draco::TextureMap::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 110 · prototype

```
void draco::TextureMap::Copy(const TextureMap & src)
```

Комментарий исходника

```
Copies texture map data from the |src| texture map to this texture map.
```

<a id="sym-423037"></a>

## draco::TextureMap::SetProperties

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 115 · prototype

```
void draco::TextureMap::SetProperties(Type type)
```

Комментарий исходника

```
Sets the mapping information between the texture and the target mesh.
|tex_coord_index| is the local index of the texture coordinates that is
used to map the texture on the mesh.
```

<a id="sym-423038"></a>

## draco::TextureMap::SetProperties

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 116 · prototype

```
void draco::TextureMap::SetProperties(Type type,int tex_coord_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-423039"></a>

## draco::TextureMap::SetProperties

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 117 · prototype

```
void draco::TextureMap::SetProperties(Type type,WrappingMode wrapping_mode,int tex_coord_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-423040"></a>

## draco::TextureMap::SetProperties

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 119 · prototype

```
void draco::TextureMap::SetProperties(Type type,WrappingMode wrapping_mode,int tex_coord_index,FilterType min_filter,FilterType mag_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-423041"></a>

## draco::TextureMap::SetTexture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 127 · prototype

```
void draco::TextureMap::SetTexture(std::unique_ptr<Texture> texture)
```

Комментарий исходника

```
Set texture and transfer its ownership to the TextureMap object.

Note that this should not be used if this TextureMap is part of a
MaterialLibrary. For such cases, the TextureMap's texture should refer to
an entry in the MaterialLibrary's TextureLibrary.
```

<a id="sym-423042"></a>

## draco::TextureMap::SetTexture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 131 · prototype

```
void draco::TextureMap::SetTexture(Texture * texture)
```

Комментарий исходника

```
Set texture and without transferring the ownership. The caller needs to
ensure the texture is valid during the lifetime of the TextureMap object.
```

<a id="sym-423043"></a>

## draco::TextureMap::SetTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 133 · prototype

```
void draco::TextureMap::SetTransform(const TextureTransform & transform)
```

Реализация для этой записи пока не установлена.

<a id="sym-423044"></a>

## draco::TextureMap::texture_transform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 134 · function

```
const TextureTransform & draco::TextureMap::texture_transform() const
```

Границы Ctags · строки 134–136

```
135 Возвращает texture_transform_
```

<a id="sym-423045"></a>

## draco::TextureMap::texture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 138 · function

```
const Texture * draco::TextureMap::texture() const
```

AST · строки 138–138

```
138 Возвращает texture_
```

<a id="sym-423046"></a>

## draco::TextureMap::texture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 139 · function

```
Texture * draco::TextureMap::texture()
```

AST · строки 139–139

```
139 Возвращает texture_
```

<a id="sym-423047"></a>

## draco::TextureMap::type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 140 · function

```
Type draco::TextureMap::type() const
```

AST · строки 140–140

```
140 Возвращает type_
```

<a id="sym-423048"></a>

## draco::TextureMap::wrapping_mode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 141 · function

```
WrappingMode draco::TextureMap::wrapping_mode() const
```

AST · строки 141–141

```
141 Возвращает wrapping_mode_
```

<a id="sym-423049"></a>

## draco::TextureMap::tex_coord_index

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 142 · function

```
int draco::TextureMap::tex_coord_index() const
```

AST · строки 142–142

```
142 Возвращает tex_coord_index_
```

<a id="sym-423050"></a>

## draco::TextureMap::min_filter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 143 · function

```
FilterType draco::TextureMap::min_filter() const
```

AST · строки 143–143

```
143 Возвращает min_filter_
```

<a id="sym-423051"></a>

## draco::TextureMap::mag_filter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 144 · function

```
FilterType draco::TextureMap::mag_filter() const
```

AST · строки 144–144

```
144 Возвращает mag_filter_
```

<a id="sym-423052"></a>

## draco::TextureMap::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_map.h, строка 146 · prototype

```
TextureMap & draco::TextureMap::operator =(TextureMap &&)
```

Явное объявление · строки 146–146

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-423053"></a>

## draco::TextureTransform::TextureTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 31 · prototype

```
draco::TextureTransform::TextureTransform()
```

Реализация для этой записи пока не установлена.

<a id="sym-423054"></a>

## draco::TextureTransform::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 34 · prototype

```
void draco::TextureTransform::Clear()
```

Комментарий исходника

```
Resets the values back to defaults.
```

<a id="sym-423055"></a>

## draco::TextureTransform::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 38 · prototype

```
void draco::TextureTransform::Copy(const TextureTransform & src)
```

Комментарий исходника

```
Copies texture transform data from the |src| texture transform to this
texture transform.
```

<a id="sym-423056"></a>

## draco::TextureTransform::IsDefault

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 41 · prototype

```
bool draco::TextureTransform::IsDefault(const TextureTransform & tt)
```

Комментарий исходника

```
Returns true if |tt| contains all default values.
```

<a id="sym-423057"></a>

## draco::TextureTransform::IsOffsetSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 43 · prototype

```
bool draco::TextureTransform::IsOffsetSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-423058"></a>

## draco::TextureTransform::IsRotationSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 44 · prototype

```
bool draco::TextureTransform::IsRotationSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-423059"></a>

## draco::TextureTransform::IsScaleSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 45 · prototype

```
bool draco::TextureTransform::IsScaleSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-423060"></a>

## draco::TextureTransform::IsTexCoordSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 46 · prototype

```
bool draco::TextureTransform::IsTexCoordSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-423061"></a>

## draco::TextureTransform::set_offset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 48 · function

```
void draco::TextureTransform::set_offset(const std::array<double,2> & offset)
```

Выполняет присваивание offset_ из offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в offset_ значение offset
```

<a id="sym-423062"></a>

## draco::TextureTransform::offset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 49 · function

```
const std::array<double,2> & draco::TextureTransform::offset() const
```

Границы Ctags · строки 49–49

```
49 Возвращает offset_
```

<a id="sym-423063"></a>

## draco::TextureTransform::set_scale

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 50 · function

```
void draco::TextureTransform::set_scale(const std::array<double,2> & scale)
```

Выполняет присваивание scale_ из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в scale_ значение scale
```

<a id="sym-423064"></a>

## draco::TextureTransform::scale

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 51 · function

```
const std::array<double,2> & draco::TextureTransform::scale() const
```

Границы Ctags · строки 51–51

```
51 Возвращает scale_
```

<a id="sym-423065"></a>

## draco::TextureTransform::set_rotation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 53 · function

```
void draco::TextureTransform::set_rotation(double rotation)
```

Выполняет присваивание rotation_ из rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в rotation_ значение rotation
```

<a id="sym-423066"></a>

## draco::TextureTransform::rotation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 54 · function

```
double draco::TextureTransform::rotation() const
```

AST · строки 54–54

```
54 Возвращает rotation_
```

<a id="sym-423067"></a>

## draco::TextureTransform::set_tex_coord

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 55 · function

```
void draco::TextureTransform::set_tex_coord(int tex_coord)
```

Выполняет присваивание tex_coord_ из tex_coord. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в tex_coord_ значение tex_coord
```

<a id="sym-423068"></a>

## draco::TextureTransform::tex_coord

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 56 · function

```
int draco::TextureTransform::tex_coord() const
```

AST · строки 56–56

```
56 Возвращает tex_coord_
```

<a id="sym-423069"></a>

## draco::TextureTransform::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 58 · prototype

```
bool draco::TextureTransform::operator ==(const TextureTransform & tt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-423070"></a>

## draco::TextureTransform::GetDefaultOffset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 61 · function

```
std::array<double,2> draco::TextureTransform::GetDefaultOffset()
```

AST · строки 61–61

```
61 Возвращает {0.0, 0.0}
```

<a id="sym-423071"></a>

## draco::TextureTransform::GetDefaultRotation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 62 · function

```
float draco::TextureTransform::GetDefaultRotation()
```

AST · строки 62–62

```
62 Возвращает 0.0
```

<a id="sym-423072"></a>

## draco::TextureTransform::GetDefaultScale

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 63 · function

```
std::array<double,2> draco::TextureTransform::GetDefaultScale()
```

AST · строки 63–63

```
63 Возвращает {0.0, 0.0}
```

<a id="sym-423073"></a>

## draco::TextureTransform::GetDefaultTexCoord

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_transform.h, строка 64 · function

```
int draco::TextureTransform::GetDefaultTexCoord()
```

AST · строки 64–64

```
64 Возвращает -1
```

<a id="sym-423074"></a>

## draco::TextureUtils::GetTargetStem

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 35 · prototype

```
std::string draco::TextureUtils::GetTargetStem(const Texture & texture)
```

Комментарий исходника

```
Returns |texture| image stem (file basename without extension) based on the
source image filename or an empty string when source image is not set.
```

<a id="sym-423075"></a>

## draco::TextureUtils::GetOrGenerateTargetStem

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 40 · prototype

```
std::string draco::TextureUtils::GetOrGenerateTargetStem(const Texture & texture,int index,const std::string & suffix)
```

Комментарий исходника

```
Returns |texture| image stem (file basename without extension) based on the
source image filename or a name generated from |index| and |suffix| like
"Texture5_BaseColor" when source image is not set.
```

<a id="sym-423076"></a>

## draco::TextureUtils::GetTargetFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 45 · prototype

```
ImageFormat draco::TextureUtils::GetTargetFormat(const Texture & texture)
```

Комментарий исходника

```
Returns |texture| format based on compression settings, the source image
mime type or the source image filename.
```

<a id="sym-423077"></a>

## draco::TextureUtils::GetTargetExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 49 · prototype

```
std::string draco::TextureUtils::GetTargetExtension(const Texture & texture)
```

Комментарий исходника

```
Returns |texture| image file extension based on compression settings, the
source image mime type or the source image filename.
```

<a id="sym-423078"></a>

## draco::TextureUtils::GetSourceFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 53 · prototype

```
ImageFormat draco::TextureUtils::GetSourceFormat(const Texture & texture)
```

Комментарий исходника

```
Returns |texture| format based on source image mime type or the source
image filename.
```

<a id="sym-423079"></a>

## draco::TextureUtils::GetFormat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 57 · prototype

```
ImageFormat draco::TextureUtils::GetFormat(const std::string & extension)
```

Комментарий исходника

```
Returns image format corresponding to a given image file |extension|. NONE
is returned when |extension| is empty or unknown.
```

<a id="sym-423080"></a>

## draco::TextureUtils::GetExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 61 · prototype

```
std::string draco::TextureUtils::GetExtension(ImageFormat format)
```

Комментарий исходника

```
Returns image file extension corresponding to a given image |format|. Empty
extension is returned when the |format| is NONE.
```

<a id="sym-423081"></a>

## draco::TextureUtils::ComputeRequiredNumChannels

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 67 · prototype

```
int draco::TextureUtils::ComputeRequiredNumChannels(const Texture & texture,const MaterialLibrary & material_library)
```

Комментарий исходника

```
Returns the number of channels required for encoding a |texture| from a
given |material_library|, taking into account texture opacity and assuming
that occlusion and metallic-roughness texture maps may share a texture.
TODO(vytyaz): Move this and FindTextures() to MaterialLibrary class.
```

<a id="sym-423082"></a>

## draco::TextureUtils::FindTextures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/texture/texture_utils.h, строка 70 · prototype

```
std::vector<const Texture * > draco::TextureUtils::FindTextures(const TextureMap::Type texture_type,const MaterialLibrary * material_library)
```

Реализация для этой записи пока не установлена.

<a id="sym-423083"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::FIoStoreInsightsAnalyzer

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.cpp, строка 14 · function

```
UE::IoStoreInsights::FIoStoreInsightsAnalyzer::FIoStoreInsightsAnalyzer(TraceServices::IAnalysisSession & InSession,FIoStoreInsightsProvider & InIoStoreProvider)
```

AST · строки 14–18

```
15 Инициализирует — : Session(InSession) , Provider(InIoStoreProvider)
17 Пустое тело функции.
```

<a id="sym-423084"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::OnAnalysisBegin

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.cpp, строка 22 · function

```
void UE::IoStoreInsights::FIoStoreInsightsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 22–32

```
24 Объявляет — Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
26 Вызывает Builder.RouteEvent(RouteId_BackendName, "IoStore", "BackendName")
27 Вызывает Builder.RouteEvent(RouteId_RequestCreate, "IoStore", "RequestCreate")
28 Вызывает Builder.RouteEvent(RouteId_RequestStarted, "IoStore", "RequestStarted")
29 Вызывает Builder.RouteEvent(RouteId_RequestCompleted, "IoStore", "RequestCompleted")
30 Вызывает Builder.RouteEvent(RouteId_RequestFailed, "IoStore", "RequestFailed")
31 Вызывает Builder.RouteEvent(RouteId_PackageMapping, "Package", "PackageMapping")
```

<a id="sym-423085"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::OnEvent

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.cpp, строка 36 · function

```
bool UE::IoStoreInsights::FIoStoreInsightsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 36–178

```
38 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FIoStoreInsightsAnalyzer"))
39 Объявляет — const auto& EventData = Context.EventData;
41 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
42 Выбор ветви — switch (RouteId)
44   Ветка RouteId_BackendName
46     Объявляет — const uint64 Backend = EventData.GetValue<uint64>("BackendHandle");
47     Объявляет — FString BackendName;
48     Если (EventData.GetString("Name", BackendName))
50       Вызывает Provider.AddBackendName(Backend, Session.StoreString(BackendName))
53     Выходит из ближайшего цикла или switch — break;
55   Ветка RouteId_RequestCreate
57     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
58     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
59     Вызывает Session.UpdateDurationSeconds(Time)
61     Объявляет — const uint64 RequestHandle = EventData.GetValue<uint64>("RequestHandle");
62     Объявляет — const uint64 BatchHandle = EventData.GetValue<uint64>("BatchHandle");
63     Объявляет — const uint32 CallstackId = EventData.GetValue<uint32>("CallstackId");
64     Объявляет — const uint64 Offset = EventData.GetValue<uint64>("Offset");
65     Объявляет — const uint64 Size = EventData.GetValue<uint64>("Size");
66     Объявляет — const uint32 ChunkIdHash = EventData.GetValue<uint32>("ChunkIdHash");
67     Объявляет — const uint8 ChunkType = EventData.GetValue<uint8>("ChunkType");
68     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
69     Если (!ActiveRequestsMap.Contains(RequestHandle))
71       Объявляет — FString PackageName, ExtraTag;
72       Объявляет — uint64 PackageId;
73       Вызывает GetPackageDetailFromMetadata(Context, ThreadId, PackageName, ExtraTag, PackageId)
74       Объявляет — uint32 IoStoreRequestIndex = Provider.GetIoStoreRequestIndex(ChunkIdHash, ChunkType, Offset, Size, CallstackId, PackageId, *PackageName, *ExtraTag);
76       Объявляет — uint64 ActivityIndex = Provider.BeginIoStoreActivity(IoStoreRequestIndex, EIoStoreActivityType::Request_Pending, ThreadId, 0, Time);
77       Вызывает ActiveRequestsMap.Emplace( RequestHandle, {IoStoreRequestIndex, ActivityIndex} )
79     Иначе
84     Выходит из ближайшего цикла или switch — break;
86   Ветка RouteId_RequestUnresolved
88     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
89     Объявляет — const double Time = Context.EventTime.AsSeconds(Cycle);
91     Вызывает Session.UpdateDurationSeconds(Time)
93     Объявляет — const uint64 RequestHandle = EventData.GetValue<uint64>("RequestHandle");
94     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
95     Объявляет — const uint64 Size = 0;
96     Объявляет — const bool bFailed = true;
98     Если (const FPendingActivity* FindRead = ActiveReadsMap.Find(RequestHandle))
100       Вызывает Provider.EndIoStoreActivity(FindRead->IoStoreRequestIndex, FindRead->ActivityIndex, Size, bFailed, Time)
101       Вызывает ActiveReadsMap.Remove(RequestHandle)
103     Вызывает ActiveRequestsMap.Remove(RequestHandle)
105     Выходит из ближайшего цикла или switch — break;
107   Ветка RouteId_RequestStarted
109     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
110     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
111     Вызывает Session.UpdateDurationSeconds(Time)
113     Объявляет — const uint64 RequestHandle = EventData.GetValue<uint64>("RequestHandle");
114     Объявляет — const uint64 BackendHandle = EventData.GetValue<uint64>("BackendHandle");
115     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
117     Объявляет — const FPendingRequest* Request = ActiveRequestsMap.Find(RequestHandle);
118     Если (Request == nullptr)
121       Записывает в Request значение &ActiveRequestsMap.Emplace( RequestHandle, {Provider.GetUnknownIoStoreRequestIndex(), 0} )
123     Иначе
125       Вызывает Provider.EndIoStoreActivity(Request->IoStoreRequestIndex, Request->CreateActivityIndex, 0, false, Time)
128     Объявляет — uint64 ReadIndex = Provider.BeginIoStoreActivity(Request->IoStoreRequestIndex, EIoStoreActivityType::Request_Read, ThreadId, BackendHandle, Time);
129     Объявляет — FPendingActivity& Read = ActiveReadsMap.Add(RequestHandle);
130     Записывает в Read.IoStoreRequestIndex значение Request->IoStoreRequestIndex
131     Записывает в Read.ActivityIndex значение ReadIndex
133     Выходит из ближайшего цикла или switch — break;
135   Ветка RouteId_RequestCompleted
136   Ветка RouteId_RequestFailed
138     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
139     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
140     Вызывает Session.UpdateDurationSeconds(Time)
142     Объявляет — const bool bFailed = (RouteId == RouteId_RequestFailed);
143     Объявляет — const uint64 RequestHandle = EventData.GetValue<uint64>("RequestHandle");
144     Объявляет — const uint64 Size = bFailed ? 0 : EventData.GetValue<uint64>("Size");
146     Объявляет — const FPendingActivity* FindRead = ActiveReadsMap.Find(RequestHandle);
147     Если (FindRead)
149       Вызывает Provider.EndIoStoreActivity(FindRead->IoStoreRequestIndex, FindRead->ActivityIndex, Size, bFailed, Time)
150       Вызывает ActiveReadsMap.Remove(RequestHandle)
151       Вызывает ActiveRequestsMap.Remove(RequestHandle)
153     Иначе
158     Выходит из ближайшего цикла или switch — break;
160   Ветка RouteId_PackageMapping
162     Объявляет — const TraceServices::IDefinitionProvider* DefinitionProvider = TraceServices::ReadDefinitionProvider(Session);
163     Если (DefinitionProvider)
165       Объявляет — const uint64 PackageId = EventData.GetValue<uint64>("Id");
166       Объявляет — const auto PackageNameRef = EventData.GetReferenceValue<uint32>("Package");
167       Объявляет — const auto PackageName = DefinitionProvider->Get<TraceServices::FStringDefinition>(PackageNameRef);
168       Если (PackageName && *PackageName->Display != '\0')
170         Вызывает Provider.AddPackageMapping(PackageId, PackageName->Display)
174     Выходит из ближайшего цикла или switch — break;
177 Возвращает true
```

<a id="sym-423086"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::GetPackageDetailFromMetadata

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.cpp, строка 182 · function

```
bool UE::IoStoreInsights::FIoStoreInsightsAnalyzer::GetPackageDetailFromMetadata(const FOnEventContext & Context,uint32 ThreadId,FString & OutPackageName,FString & OutExtraTag,uint64 & OutPackageId) const
```

AST · строки 182–277

```
184 Объявляет — const TraceServices::IMetadataProvider* MetadataProvider = ReadMetadataProvider(Session);
187 Объявляет — uint32 MetadataId = TraceServices::IMetadataProvider::InvalidMetadataId;
189 Объявляет — TraceServices::IEditableMetadataProvider* EditableMetadataProvider = EditMetadataProvider(Session);
190 Объявляет — TraceServices::FProviderEditScopeLock MetadataProviderEditLock(*EditableMetadataProvider);
192 Записывает в MetadataId значение EditableMetadataProvider->PinAndGetId(ThreadId)
194 Если (MetadataId == TraceServices::IMetadataProvider::InvalidMetadataId)
196   Возвращает false
200 Объявляет — struct FMetadataType { uint16 MetadataType = 0; const TraceServices::FMetadataSchema* Schema = nullptr; void Init(const TraceServices::IMetadataProvider* MetadataProvider, int& PendingMetadata, FName Name) { MetadataType = MetadataProvider->GetRegisteredMetadataType(Name); if (MetadataType != TraceServices::IMetadataProvider::InvalidMetadataId) { Schema = MetadataProvider->GetRegisteredMetadataSchema(MetadataType); if (Schema) { PendingMetadata++; } } } } MetadataTypes[3];
218 Объявляет — int PendingMetadata = 0;
220 Объявляет — TraceServices::FProviderReadScopeLock MetadataProviderReadLock(*MetadataProvider);
221 Вызывает MetadataTypes[0].Init(MetadataProvider, PendingMetadata, TEXT("Asset"))
222 Вызывает MetadataTypes[1].Init(MetadataProvider, PendingMetadata, TEXT("PackageId"))
223 Вызывает MetadataTypes[2].Init(MetadataProvider, PendingMetadata, TEXT("IoStoreTag"))
227 Объявляет — const TraceServices::IDefinitionProvider* DefinitionProvider = TraceServices::ReadDefinitionProvider(Session);
228 Если (MetadataId != TraceServices::IMetadataProvider::InvalidMetadataId && DefinitionProvider && PendingMetadata > 0)
230   Объявляет — TraceServices::FProviderReadScopeLock MetadataProviderReadLock(*MetadataProvider);
231   Вызывает MetadataProvider->EnumerateMetadata(ThreadId, MetadataId, [&MetadataTypes, &PendingMetadata, DefinitionProvider, &OutPackageName, &OutPackageId, &OutExtraTag](uint32 StackDepth, uint16 Type, const void* Data, uint32 Size) -> bool { if (Type == MetadataTypes[0].MetadataType && MetadataTypes[0].Schema) // Asset metadata { TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider); const auto Reader = MetadataTypes[0].Schema->Reader(); const auto PackageNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 2); // { 0:Name, 1:Class, 2:Package } const auto PackageName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*PackageNameRef); if (PackageName) { OutPackageName = PackageName->Display; } PendingMetadata--; } else if (Type == MetadataTypes[1].MetadataType && MetadataTypes[1].Schema) // PackageId metadata { TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider); const auto Reader = MetadataTypes[1].Schema->Reader(); const auto PackageId = Reader.GetValueAs<uint64>((uint8*)Data, 0); // { 0:PackageId } if (PackageId) { OutPackageId = *PackageId; } PendingMetadata--; } else if (Type == MetadataTypes[2].MetadataType && MetadataTypes[2].Schema) // IoStoreTag metadata { TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider); const auto Reader = MetadataTypes[2].Schema->Reader(); const auto TagNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 0); // { 0:Tag } const auto TagName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*TagNameRef); if (TagName) { OutExtraTag = TagName->Display; } PendingMetadata--; } return (PendingMetadata > 0); })
273   Возвращает true
276 Возвращает false
```

<a id="sym-423087"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::GetPackageDetailFromMetadata::FMetadataType::Init

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.cpp, строка 205 · function

```
void UE::IoStoreInsights::FIoStoreInsightsAnalyzer::GetPackageDetailFromMetadata::FMetadataType::Init(const TraceServices::IMetadataProvider * MetadataProvider,int & PendingMetadata,FName Name)
```

AST · строки 205–216

```
207 Записывает в MetadataType значение MetadataProvider->GetRegisteredMetadataType(Name)
208 Если (MetadataType != TraceServices::IMetadataProvider::InvalidMetadataId)
210   Записывает в Schema значение MetadataProvider->GetRegisteredMetadataSchema(MetadataType)
211   Если (Schema)
213     Операция — PendingMetadata++
```

<a id="sym-423088"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::GetPackageDetailFromMetadata::__anon1e4afb670102

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.cpp, строка 233 · function

```
bool UE::IoStoreInsights::FIoStoreInsightsAnalyzer::GetPackageDetailFromMetadata::__anon1e4afb670102(uint32 StackDepth, uint16 Type, const void* Data, uint32 Size)
```

Лямбда AST · строки 233–271

```
232 Захват лямбды — [&MetadataTypes, &PendingMetadata, DefinitionProvider, &OutPackageName, &OutPackageId, &OutExtraTag]
234 Если (Type == MetadataTypes[0].MetadataType && MetadataTypes[0].Schema)
236   Объявляет — TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider);
237   Объявляет — const auto Reader = MetadataTypes[0].Schema->Reader();
238   Объявляет — const auto PackageNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 2);
239   Объявляет — const auto PackageName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*PackageNameRef);
240   Если (PackageName)
242     Записывает в OutPackageName значение PackageName->Display
244   Операция — PendingMetadata--
246 Иначе
246   Если (Type == MetadataTypes[1].MetadataType && MetadataTypes[1].Schema)
248     Объявляет — TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider);
249     Объявляет — const auto Reader = MetadataTypes[1].Schema->Reader();
250     Объявляет — const auto PackageId = Reader.GetValueAs<uint64>((uint8*)Data, 0);
251     Если (PackageId)
253       Записывает в OutPackageId значение *PackageId
255     Операция — PendingMetadata--
257   Иначе
257     Если (Type == MetadataTypes[2].MetadataType && MetadataTypes[2].Schema)
259       Объявляет — TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider);
260       Объявляет — const auto Reader = MetadataTypes[2].Schema->Reader();
261       Объявляет — const auto TagNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 0);
262       Объявляет — const auto TagName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*TagNameRef);
263       Если (TagName)
265         Записывает в OutExtraTag значение TagName->Display
268       Операция — PendingMetadata--
270 Возвращает (PendingMetadata > 0)
```

<a id="sym-423089"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::FIoStoreInsightsAnalyzer

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.h, строка 20 · prototype

```
UE::IoStoreInsights::FIoStoreInsightsAnalyzer::FIoStoreInsightsAnalyzer(TraceServices::IAnalysisSession & InSession,FIoStoreInsightsProvider & InIoStoreProvider)
```

[Разбор связанной реализации](symbols-0424.md#sym-423083)

<a id="sym-423090"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::OnAnalysisBegin

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.h, строка 22 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0424.md#sym-423084)

<a id="sym-423091"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::OnEvent

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.h, строка 23 · prototype

```
bool UE::IoStoreInsights::FIoStoreInsightsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0424.md#sym-423085)

<a id="sym-423092"></a>

## UE::IoStoreInsights::FIoStoreInsightsAnalyzer::GetPackageDetailFromMetadata

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Analyzers/IoStoreInsightsAnalyzer.h, строка 26 · prototype

```
bool UE::IoStoreInsights::FIoStoreInsightsAnalyzer::GetPackageDetailFromMetadata(const FOnEventContext & Context,uint32 ThreadId,FString & OutPackageName,FString & OutExtraTag,uint64 & OutPackageId) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423086)

<a id="sym-423093"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::Get

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.cpp, строка 22 · function

```
FIoStoreInsightsModule & UE::IoStoreInsights::FIoStoreInsightsModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<FIoStoreInsightsModule>("IoStoreInsights")
```

<a id="sym-423094"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::StartupModule

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.cpp, строка 29 · function

```
void UE::IoStoreInsights::FIoStoreInsightsModule::StartupModule()
```

AST · строки 29–37

```
31 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
32 Вызывает IModularFeatures::Get().RegisterModularFeature(Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
34 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
35 Объявляет — FOnRegisterMajorTabExtensions& TimingProfilerLayoutExtension = UnrealInsightsModule.OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
36 Вызывает TimingProfilerLayoutExtension.AddRaw(this, &FIoStoreInsightsModule::RegisterTimingProfilerLayoutExtensions)
```

<a id="sym-423095"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::ShutdownModule

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.cpp, строка 41 · function

```
void UE::IoStoreInsights::FIoStoreInsightsModule::ShutdownModule()
```

AST · строки 41–51

```
43 Если (IUnrealInsightsModule* UnrealInsightsModule = FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"))
45   Объявляет — FOnRegisterMajorTabExtensions& TimingProfilerLayoutExtension = UnrealInsightsModule->OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
46   Вызывает TimingProfilerLayoutExtension.RemoveAll(this)
49 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
50 Вызывает IModularFeatures::Get().UnregisterModularFeature(Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-423096"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::RegisterTimingProfilerLayoutExtensions

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.cpp, строка 55 · function

```
void UE::IoStoreInsights::FIoStoreInsightsModule::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 55–76

```
57 Записывает в InsightsTabManager значение InOutExtender.GetTabManager()
59 Объявляет — FMinorTabConfig& MinorTabConfig = InOutExtender.AddMinorTabConfig();
60 Записывает в MinorTabConfig.TabId значение Private::ViewTab
61 Записывает в MinorTabConfig.TabLabel значение LOCTEXT("IoStoreTabTitle", "IoStore View")
62 Записывает в MinorTabConfig.TabTooltip значение LOCTEXT("IoStoreTabTitleTooltip", "Opens the IoStore View tab, allows for diagnostics of IoStore data.")
63 Записывает в MinorTabConfig.TabIcon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Plugin.TreeItem")
64 Записывает в MinorTabConfig.WorkspaceGroup значение InOutExtender.GetWorkspaceGroup()
65 Записывает в MinorTabConfig.OnSpawnTab значение FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(IoStoreAnalysisView, SIoStoreAnalysisTab) ]; })
75 Вызывает InOutExtender.GetLayoutExtender().ExtendLayout(Private::ViewTab, ELayoutExtensionPosition::Before, FTabManager::FTab(Private::ViewTab, ETabState::ClosedTab))
```

<a id="sym-423097"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::RegisterTimingProfilerLayoutExtensions::__anond3efe81f0102

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.cpp, строка 66 · function

```
UE::IoStoreInsights::FIoStoreInsightsModule::RegisterTimingProfilerLayoutExtensions::__anond3efe81f0102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 66–73

```
65 Захват лямбды — [this]
67 Возвращает SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(IoStoreAnalysisView, SIoStoreAnalysisTab) ]
```

<a id="sym-423098"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::GetIoStoreAnalysisViewTab

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.cpp, строка 80 · function

```
TSharedPtr<SIoStoreAnalysisTab> UE::IoStoreInsights::FIoStoreInsightsModule::GetIoStoreAnalysisViewTab(bool bInvoke)
```

AST · строки 80–90

```
82 Если (bInvoke)
84   Если (TSharedPtr<FTabManager> TabManagerPin = InsightsTabManager.Pin())
86     Вызывает TabManagerPin->TryInvokeTab(Private::ViewTab)
89 Возвращает IoStoreAnalysisView.Pin()
```

<a id="sym-423099"></a>

## IMPLEMENT_MODULE

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.cpp, строка 94 · prototype

```
IMPLEMENT_MODULE(UE::IoStoreInsights::FIoStoreInsightsModule,IoStoreInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-423100"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::Get

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.h, строка 19 · prototype

```
FIoStoreInsightsModule & UE::IoStoreInsights::FIoStoreInsightsModule::Get()
```

[Разбор связанной реализации](symbols-0424.md#sym-423093)

<a id="sym-423101"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::StartupModule

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.h, строка 21 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0424.md#sym-423094)

<a id="sym-423102"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::ShutdownModule

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.h, строка 22 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0424.md#sym-423095)

<a id="sym-423103"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::GetIoStoreAnalysisViewTab

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.h, строка 24 · prototype

```
TSharedPtr<SIoStoreAnalysisTab> UE::IoStoreInsights::FIoStoreInsightsModule::GetIoStoreAnalysisViewTab(bool bInvoke)
```

[Разбор связанной реализации](symbols-0424.md#sym-423098)

<a id="sym-423104"></a>

## UE::IoStoreInsights::FIoStoreInsightsModule::RegisterTimingProfilerLayoutExtensions

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsModule.h, строка 27 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsModule::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0424.md#sym-423096)

<a id="sym-423105"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetModuleInfo

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.cpp, строка 14 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 14–18

```
16 Записывает в OutModuleInfo.Name значение ModuleName
17 Записывает в OutModuleInfo.DisplayName значение TEXT("IoStore")
```

<a id="sym-423106"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::OnAnalysisBegin

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.cpp, строка 22 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 22–27

```
24 Объявляет — TSharedPtr<FIoStoreInsightsProvider> IoStoreProvider = MakeShared<FIoStoreInsightsProvider>(InSession);
25 Вызывает InSession.AddProvider(FIoStoreInsightsProvider::ProviderName, IoStoreProvider)
26 Вызывает InSession.AddAnalyzer(new FIoStoreInsightsAnalyzer(InSession, *IoStoreProvider))
```

<a id="sym-423107"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetLoggers

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.cpp, строка 31 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 31–34

```
33 Вызывает OutLoggers.Add(TEXT("IoStore"))
```

<a id="sym-423108"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::GenerateReports

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.cpp, строка 38 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-423109"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::~FIoStoreInsightsTraceModule

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.h, строка 13 · prototype

```
UE::IoStoreInsights::FIoStoreInsightsTraceModule::~FIoStoreInsightsTraceModule()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423110"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetModuleInfo

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.h, строка 16 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0424.md#sym-423105)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-423111"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::OnAnalysisBegin

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.h, строка 17 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0424.md#sym-423106)

<a id="sym-423112"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetLoggers

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.h, строка 18 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0424.md#sym-423107)

<a id="sym-423113"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::GenerateReports

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.h, строка 19 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0424.md#sym-423108)

<a id="sym-423114"></a>

## UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetCommandLineArgument

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/IoStoreInsightsTraceModule.h, строка 20 · function

```
const TCHAR * UE::IoStoreInsights::FIoStoreInsightsTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "iostoretrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("iostoretrace")
```

<a id="sym-423115"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::FIoStoreInsightsProvider

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 11 · function

```
UE::IoStoreInsights::FIoStoreInsightsProvider::FIoStoreInsightsProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 11–16

```
12 Инициализирует — : Session(InSession) , IoStoreRequests(InSession.GetLinearAllocator(), 1024) , IoStoreRequestStates(InSession.GetLinearAllocator(), 1024)
15 Пустое тело функции.
```

<a id="sym-423116"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::EnumerateIoStoreRequests

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 20 · function

```
void UE::IoStoreInsights::FIoStoreInsightsProvider::EnumerateIoStoreRequests(TFunctionRef<bool (const FIoStoreRequest &,const Timeline &)> Callback) const
```

AST · строки 20–30

```
22 Цикл — for (uint64 IoStoreRequestIndex = 0, IoStoreRequestCount = IoStoreRequests.Num(); IoStoreRequestIndex < IoStoreRequestCount; ++IoStoreRequestIndex)
24   Объявляет — const FIoStoreRequestInfoInternal& IoStoreRequestInfoInternal = IoStoreRequests[IoStoreRequestIndex];
25   Если (!Callback(IoStoreRequestInfoInternal.IoStoreRequestInfo, *IoStoreRequestInfoInternal.ActivityTimeline))
27     Завершает вызов без значения
```

<a id="sym-423117"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::GetIoStoreRequestIndex

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 34 · function

```
uint32 UE::IoStoreInsights::FIoStoreInsightsProvider::GetIoStoreRequestIndex(uint32 ChunkIdHash,uint8 ChunkType,uint64 Offset,uint64 Size,uint32 CallstackId,uint64 PackageId,const TCHAR * PackageName,const TCHAR * ExtraTag)
```

AST · строки 34–57

```
36 Объявляет — uint32 IoStoreRequestIndex = static_cast<uint32>(IoStoreRequests.Num());
37 Объявляет — FIoStoreRequestInfoInternal& IoStoreRequestInfo = IoStoreRequests.PushBack();
38 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.IoStoreRequestIndex значение IoStoreRequestIndex
39 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.ChunkIdHash значение ChunkIdHash
40 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.ChunkType значение ChunkType
41 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.Offset значение Offset
42 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.Size значение Size
43 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.PackageId значение PackageId
44 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.CallstackId значение CallstackId
45 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.PackageName значение Session.StoreString(PackageName)
46 Записывает в IoStoreRequestInfo.IoStoreRequestInfo.ExtraTag значение Session.StoreString(ExtraTag)
47 Записывает в IoStoreRequestInfo.ActivityTimeline значение MakeShared<TimelineInternal>(Session.GetLinearAllocator())
49 Если (*PackageName == '\0' && PackageId != 0)
51   Объявляет — TArray<uint32>& PendingPackageRequestIndices = PendingPackageNameMap.FindOrAdd(PackageId);
52   Вызывает PendingPackageRequestIndices.Add(IoStoreRequestIndex)
56 Возвращает IoStoreRequestIndex
```

<a id="sym-423118"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::GetUnknownIoStoreRequestIndex

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 61 · function

```
uint32 UE::IoStoreInsights::FIoStoreInsightsProvider::GetUnknownIoStoreRequestIndex()
```

AST · строки 61–64

```
63 Возвращает GetIoStoreRequestIndex(0, 0, 0, 0, 0, 0, TEXT("unknown"),TEXT(""))
```

<a id="sym-423119"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::BeginIoStoreActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 68 · function

```
uint64 UE::IoStoreInsights::FIoStoreInsightsProvider::BeginIoStoreActivity(uint32 IoStoreRequestIndex,EIoStoreActivityType Type,uint32 ThreadId,uint64 BackendHandle,double Time)
```

AST · строки 68–94

```
70 Объявляет — FIoStoreRequestInfoInternal& IoStoreRequestInfo = IoStoreRequests[IoStoreRequestIndex];
71 Объявляет — FIoStoreActivity& IoStoreActivity = IoStoreRequestStates.PushBack();
72 Записывает в IoStoreActivity.IoStoreRequest значение &IoStoreRequestInfo.IoStoreRequestInfo
73 Записывает в IoStoreActivity.ActualSize значение 0
74 Записывает в IoStoreActivity.StartTime значение Time
75 Записывает в IoStoreActivity.EndTime значение std::numeric_limits<double>::infinity()
76 Записывает в IoStoreActivity.ThreadId значение ThreadId
77 Записывает в IoStoreActivity.ActivityType значение Type
78 Записывает в IoStoreActivity.Failed значение false
80 Объявляет — const TCHAR** BackendNamePtr = BackendNameMap.Find(BackendHandle);
81 Если (BackendNamePtr)
83   Записывает в IoStoreActivity.BackendName значение (*BackendNamePtr)
85 Иначе
87   Записывает в IoStoreActivity.BackendName значение TEXT("(Unknown)")
88   Объявляет — TArray<FIoStoreActivity*> PendingBackendNameItems = PendingBackendNameMap.FindOrAdd(BackendHandle);
89   Вызывает PendingBackendNameItems.Add(&IoStoreActivity)
93 Возвращает IoStoreRequestInfo.ActivityTimeline->AppendBeginEvent(Time, &IoStoreActivity)
```

<a id="sym-423120"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::EndIoStoreActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 98 · function

```
void UE::IoStoreInsights::FIoStoreInsightsProvider::EndIoStoreActivity(uint32 IoStoreRequestIndex,uint64 ActivityIndex,uint64 ActualSize,bool Failed,double Time)
```

AST · строки 98–106

```
100 Объявляет — FIoStoreRequestInfoInternal& IoStoreRequestInfo = IoStoreRequests[IoStoreRequestIndex];
101 Объявляет — FIoStoreActivity* Activity = IoStoreRequestInfo.ActivityTimeline->EndEvent(ActivityIndex, Time);
102 Вызывает check(Activity->IoStoreRequest == &IoStoreRequestInfo.IoStoreRequestInfo)
103 Записывает в Activity->ActualSize значение ActualSize
104 Записывает в Activity->Failed значение Failed
105 Записывает в Activity->EndTime значение Time
```

<a id="sym-423121"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::AddPackageMapping

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 110 · function

```
void UE::IoStoreInsights::FIoStoreInsightsProvider::AddPackageMapping(uint64 PackageId,const TCHAR * PackageName)
```

AST · строки 110–127

```
112 Вызывает PackageMap.Add(PackageId, PackageName)
115 Объявляет — const TArray<uint32>* PendingPackageRequestIndicesPtr = PendingPackageNameMap.Find(PackageId);
116 Если (PendingPackageRequestIndicesPtr != nullptr && *PackageName != '\0')
118   Объявляет — const TCHAR* StoredPackageName = Session.StoreString(PackageName);
119   Перебор — for (uint32 IoStoreRequestIndex : *PendingPackageRequestIndicesPtr)
121     Объявляет — FIoStoreRequestInfoInternal& IoStoreRequestInfoInternal = IoStoreRequests[IoStoreRequestIndex];
122     Записывает в IoStoreRequestInfoInternal.IoStoreRequestInfo.PackageName значение StoredPackageName
125   Вызывает PendingPackageNameMap.Remove(PackageId)
```

<a id="sym-423122"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::AddBackendName

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 131 · function

```
void UE::IoStoreInsights::FIoStoreInsightsProvider::AddBackendName(uint64 BackendHandle,const TCHAR * BackendName)
```

AST · строки 131–145

```
133 Вызывает BackendNameMap.Add(BackendHandle, BackendName)
135 Объявляет — const TArray<FIoStoreActivity*>* PendingBackendNameItemsPtr = PendingBackendNameMap.Find(BackendHandle);
136 Если (PendingBackendNameItemsPtr != nullptr && *BackendName != '\0')
138   Перебор — for ( FIoStoreActivity* IoStoreActivity : (*PendingBackendNameItemsPtr) )
140     Записывает в IoStoreActivity->BackendName значение BackendName
143   Вызывает PendingBackendNameMap.Remove(BackendHandle)
```

<a id="sym-423123"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::GetIoStoreRequest

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 149 · function

```
const FIoStoreRequest & UE::IoStoreInsights::FIoStoreInsightsProvider::GetIoStoreRequest(uint32 IoStoreRequestIndex) const
```

Границы Ctags · строки 149–153

```
151 Вызывает check(IoStoreRequestIndex < IoStoreRequests.Num())
152 Возвращает IoStoreRequests[IoStoreRequestIndex].IoStoreRequestInfo
```

<a id="sym-423124"></a>

## UE::IoStoreInsights::ReadIoStoreInsightsProvider

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 157 · function

```
const IIoStoreInsightsProvider * UE::IoStoreInsights::ReadIoStoreInsightsProvider(const TraceServices::IAnalysisSession & Session)
```

AST · строки 157–161

```
159 Вызывает Session.ReadAccessCheck()
160 Возвращает Session.ReadProvider<IIoStoreInsightsProvider>(FIoStoreInsightsProvider::ProviderName)
```

<a id="sym-423125"></a>

## UE::IoStoreInsights::LexToString

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.cpp, строка 165 · function

```
const TCHAR * UE::IoStoreInsights::LexToString(EIoStoreActivityType ActivityType)
```

AST · строки 165–174

```
167 Объявляет — static const TCHAR* Items[(int)EIoStoreActivityType::Count] = { TEXT("Pending"), TEXT("Read"), };
173 Возвращает (ActivityType < EIoStoreActivityType::Count) ? Items[(int)ActivityType] : TEXT("Invalid")
```

<a id="sym-423126"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::FIoStoreInsightsProvider

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 27 · prototype

```
UE::IoStoreInsights::FIoStoreInsightsProvider::FIoStoreInsightsProvider(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0424.md#sym-423115)

<a id="sym-423127"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::~FIoStoreInsightsProvider

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 28 · prototype

```
UE::IoStoreInsights::FIoStoreInsightsProvider::~FIoStoreInsightsProvider()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423128"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::EnumerateIoStoreRequests

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 30 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsProvider::EnumerateIoStoreRequests(TFunctionRef<bool (const FIoStoreRequest &,const Timeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423116)

<a id="sym-423129"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::GetIoStoreRequestIndex

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 32 · prototype

```
uint32 UE::IoStoreInsights::FIoStoreInsightsProvider::GetIoStoreRequestIndex(uint32 ChunkIdHash,uint8 ChunkType,uint64 Offset,uint64 Size,uint32 CallstackId,uint64 PackageId,const TCHAR * PackageName,const TCHAR * ExtraTag)
```

[Разбор связанной реализации](symbols-0424.md#sym-423117)

<a id="sym-423130"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::GetUnknownIoStoreRequestIndex

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 33 · prototype

```
uint32 UE::IoStoreInsights::FIoStoreInsightsProvider::GetUnknownIoStoreRequestIndex()
```

[Разбор связанной реализации](symbols-0424.md#sym-423118)

<a id="sym-423131"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::BeginIoStoreActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 35 · prototype

```
uint64 UE::IoStoreInsights::FIoStoreInsightsProvider::BeginIoStoreActivity(uint32 IoStoreRequestIndex,EIoStoreActivityType Type,uint32 ThreadId,uint64 BackendHandle,double Time)
```

[Разбор связанной реализации](symbols-0424.md#sym-423119)

<a id="sym-423132"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::EndIoStoreActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 36 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsProvider::EndIoStoreActivity(uint32 IoStoreRequestIndex,uint64 ActivityIndex,uint64 ActualSize,bool Failed,double Time)
```

[Разбор связанной реализации](symbols-0424.md#sym-423120)

<a id="sym-423133"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::AddPackageMapping

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 38 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsProvider::AddPackageMapping(uint64 PackageId,const TCHAR * PackageName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423121)

<a id="sym-423134"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::AddBackendName

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 40 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsProvider::AddBackendName(uint64 BackendHandle,const TCHAR * BackendName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423122)

<a id="sym-423135"></a>

## UE::IoStoreInsights::FIoStoreInsightsProvider::GetIoStoreRequest

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Model/IoStoreInsightsProvider.h, строка 42 · prototype

```
const FIoStoreRequest & UE::IoStoreInsights::FIoStoreInsightsProvider::GetIoStoreRequest(uint32 IoStoreRequestIndex) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423123)

<a id="sym-423136"></a>

## UE::IoStoreInsights::FActivityColumnValueGetter::GetValue

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 34 · function

```
const TOptional<FTableCellValue> UE::IoStoreInsights::FActivityColumnValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 34–55

```
36 Если (Node.IsGroup())
38   Объявляет — const FTableTreeNode& NodePtr = static_cast<const FTableTreeNode&>(Node);
39   Если (NodePtr.HasAggregatedValue(Column.GetId()))
41     Возвращает NodePtr.GetAggregatedValue(Column.GetId())
44 Иначе
46   Объявляет — const FIoStoreActivityNode& ActivityNode = static_cast<const FIoStoreActivityNode&>(Node);
47   Объявляет — const FIoStoreActivity* Activity = ActivityNode.GetActivity();
48   Если (Activity)
50     Возвращает Getter(Column, Activity)
54 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-423137"></a>

## UE::IoStoreInsights::GetActivityDisplayName

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 58 · function

```
const TCHAR * UE::IoStoreInsights::GetActivityDisplayName(const FIoStoreActivity * Activity)
```

AST · строки 58–72

```
60 Если (*Activity->IoStoreRequest->PackageName)
62   Возвращает Activity->IoStoreRequest->PackageName
64 Иначе
64   Если (*Activity->IoStoreRequest->ExtraTag)
66     Возвращает Activity->IoStoreRequest->ExtraTag
68   Иначе
70     Возвращает TEXT("(Unknown Package)")
```

<a id="sym-423138"></a>

## UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetPackage

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 77 · function

```
FTableCellValue UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetPackage(const FTableColumn & Column,const FIoStoreActivity * Activity)
```

AST · строки 77–77

```
77 Возвращает FTableCellValue(GetActivityDisplayName(Activity))
```

<a id="sym-423139"></a>

## UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetOffset

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 78 · function

```
FTableCellValue UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetOffset(const FTableColumn & Column,const FIoStoreActivity * Activity)
```

AST · строки 78–78

```
78 Возвращает FTableCellValue((int64)Activity->IoStoreRequest->Offset)
```

<a id="sym-423140"></a>

## UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetSize

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 79 · function

```
FTableCellValue UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetSize(const FTableColumn & Column,const FIoStoreActivity * Activity)
```

AST · строки 79–79

```
79 Возвращает FTableCellValue((int64)Activity->ActualSize)
```

<a id="sym-423141"></a>

## UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetDuration

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 80 · function

```
FTableCellValue UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetDuration(const FTableColumn & Column,const FIoStoreActivity * Activity)
```

Возвращает результат FTableCellValue с аргументами Activity->EndTime - Activity->StartTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает FTableCellValue(Activity->EndTime - Activity->StartTime)
```

<a id="sym-423142"></a>

## UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetChunkId

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 81 · function

```
FTableCellValue UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetChunkId(const FTableColumn & Column,const FIoStoreActivity * Activity)
```

AST · строки 81–81

```
81 Возвращает FTableCellValue((int64)Activity->IoStoreRequest->ChunkIdHash)
```

<a id="sym-423143"></a>

## UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetChunkType

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 82 · function

```
FTableCellValue UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetChunkType(const FTableColumn & Column,const FIoStoreActivity * Activity)
```

AST · строки 82–82

```
82 Возвращает FTableCellValue(FText::FromString(LexToString((EIoChunkType)Activity->IoStoreRequest->ChunkType)))
```

<a id="sym-423144"></a>

## UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetStartTime

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 83 · function

```
FTableCellValue UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetStartTime(const FTableColumn & Column,const FIoStoreActivity * Activity)
```

Возвращает результат FTableCellValue с аргументами Activity->StartTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает FTableCellValue(Activity->StartTime)
```

<a id="sym-423145"></a>

## UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetBackend

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 84 · function

```
FTableCellValue UE::IoStoreInsights::DefaultActivityFieldGetterFuncs::GetBackend(const FTableColumn & Column,const FIoStoreActivity * Activity)
```

Возвращает результат FTableCellValue с аргументами Activity->BackendName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FTableCellValue(Activity->BackendName)
```

<a id="sym-423146"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::Reset

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 89 · function

```
void UE::IoStoreInsights::FIoStoreActivityTable::Reset()
```

AST · строки 89–93

```
91 Вызывает FTable::Reset()
92 Вызывает AddDefaultColumns()
```

<a id="sym-423147"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::AddDefaultColumns

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 95 · function

```
void UE::IoStoreInsights::FIoStoreActivityTable::AddDefaultColumns()
```

AST · строки 95–253

```
97 Объявляет — using namespace UE::Insights;
101 Вызывает AddHierarchyColumn(-1, nullptr)
102 Объявляет — const TSharedRef<FTableColumn>& ColumnRef = GetColumns()[0];
103 Вызывает ColumnRef->SetInitialWidth(75.0f)
104 Вызывает ColumnRef->SetShortName(LOCTEXT("ActivityColumnName", "Hierarchy"))
105 Вызывает ColumnRef->SetTitleName(LOCTEXT("ActivityColumnTitle", "All Activities"))
106 Вызывает ColumnRef->SetDescription(LOCTEXT("ActivityColumnDesc", "Hierarchy of all activities"))
110 Объявляет — int32 ColumnIndex = 0;
111 Объявляет — auto MakeColumn = [this, &ColumnIndex]( FName InColumnName, const FText& InShortName, const FText& InTitleName, const FText& InDescription, float InWidth ) { TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(InColumnName); AddColumn(ColumnRef); FTableColumn& Column = *ColumnRef; Column.SetIndex(ColumnIndex++); Column.SetShortName(InShortName); Column.SetTitleName(InTitleName); Column.SetDescription(InDescription); Column.SetHorizontalAlignment(HAlign_Left); Column.SetInitialWidth(InWidth); return ColumnRef; };
128 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeColumn(FActivityTableColumns::ColumnRequestPackage, LOCTEXT("PackageColumnName", "Package"), LOCTEXT("PackageColumnTitle", "Package"), LOCTEXT("PackageColumnDesc", "Package Name/Tag being read"), 300.0f);
133 Объявляет — FTableColumn& Column = *ColumnRef;
134 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
135 Вызывает Column.SetDataType(ETableCellDataType::CString)
136 Вызывает Column.SetValueGetter(MakeShared<FActivityColumnValueGetter<DefaultActivityFieldGetterFuncs::GetPackage>>())
137 Вызывает Column.SetValueFormatter(MakeShared<FCStringValueFormatterAsText>())
138 Вызывает Column.SetValueSorter(MakeShared<FSorterByCStringValue>(ColumnRef))
139 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
144 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeColumn(FActivityTableColumns::ColumnRequestOffset, LOCTEXT("OffsetColumnName", "Offset"), LOCTEXT("OffsetColumnTitle", "Read Offset"), LOCTEXT("OffsetColumnDesc", "Offset into chunk that was requested"), 50.0f);
149 Объявляет — FTableColumn& Column = *ColumnRef;
150 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
151 Вызывает Column.SetDataType(ETableCellDataType::Int64)
152 Вызывает Column.SetValueGetter(MakeShared<FActivityColumnValueGetter<DefaultActivityFieldGetterFuncs::GetOffset>>())
153 Вызывает Column.SetValueFormatter(MakeShared<FInt64ValueFormatterAsNumber>())
154 Вызывает Column.SetValueSorter(MakeShared<FSorterByInt64Value>(ColumnRef))
155 Вызывает Column.SetAggregation(ETableColumnAggregation::None)
160 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeColumn(FActivityTableColumns::ColumnRequestSize, LOCTEXT("SizeColumnName", "Size"), LOCTEXT("SizeColumnTitle", "Read Size"), LOCTEXT("SizeColumnDesc", "Size of the data that was returned by the IoDispatcher"), 50.0f);
165 Объявляет — FTableColumn& Column = *ColumnRef;
166 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
167 Вызывает Column.SetDataType(ETableCellDataType::Int64)
168 Вызывает Column.SetValueGetter(MakeShared<FActivityColumnValueGetter<DefaultActivityFieldGetterFuncs::GetSize>>())
169 Вызывает Column.SetValueFormatter(MakeShared<FInt64ValueFormatterAsMemory>())
170 Вызывает Column.SetValueSorter(MakeShared<FSorterByInt64Value>(ColumnRef))
171 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
176 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeColumn(FActivityTableColumns::ColumnRequestDuration, LOCTEXT("DurationColumnName", "Duration"), LOCTEXT("DurationColumnTitle", "Request Duration"), LOCTEXT("DurationColumnDesc", "How long the request took to complete"), 50.0f);
181 Объявляет — FTableColumn& Column = *ColumnRef;
182 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
183 Вызывает Column.SetDataType(ETableCellDataType::Double)
184 Вызывает Column.SetValueGetter(MakeShared<FActivityColumnValueGetter<DefaultActivityFieldGetterFuncs::GetDuration>>())
185 Вызывает Column.SetValueFormatter(MakeShared<FDoubleValueFormatterAsTimeAuto>())
186 Вызывает Column.SetValueSorter(MakeShared<FSorterByDoubleValue>(ColumnRef))
187 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
192 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeColumn(FActivityTableColumns::ColumnRequestChunkId, LOCTEXT("ChunkIdColumnName", "ChunkId"), LOCTEXT("ChunkIdColumnTitle", "ChunkId Hash"), LOCTEXT("ChunkIdColumnDesc", "Hash of the Chunk Id"), 50.0f);
197 Объявляет — FTableColumn& Column = *ColumnRef;
198 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
199 Вызывает Column.SetDataType(ETableCellDataType::Int64)
200 Вызывает Column.SetValueGetter(MakeShared<FActivityColumnValueGetter<DefaultActivityFieldGetterFuncs::GetChunkId>>())
201 Вызывает Column.SetValueFormatter(MakeShared<FInt64ValueFormatterAsHex32>())
202 Вызывает Column.SetValueSorter(MakeShared<FSorterByInt64Value>(ColumnRef))
203 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
208 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeColumn(FActivityTableColumns::ColumnRequestChunkType, LOCTEXT("ChunkTypeName", "Chunk Type"), LOCTEXT("ChunkTypeTitle", "Chunk Type"), LOCTEXT("ChunkTypeDesc", "The type of chunk that was requested"), 50.0f);
213 Объявляет — FTableColumn& Column = *ColumnRef;
214 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
215 Вызывает Column.SetDataType(ETableCellDataType::Text)
216 Вызывает Column.SetValueGetter(MakeShared<FActivityColumnValueGetter<DefaultActivityFieldGetterFuncs::GetChunkType>>())
217 Вызывает Column.SetValueFormatter(MakeShared<FTextValueFormatter>())
218 Вызывает Column.SetValueSorter(MakeShared<FSorterByTextValue>(ColumnRef))
219 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
224 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeColumn(FActivityTableColumns::ColumnRequestStartTime, LOCTEXT("StartTimeName", "Start Time"), LOCTEXT("StartTimeTitle", "Start Time"), LOCTEXT("StartTimeDesc", "Time the request was started"), 50.0f);
229 Объявляет — FTableColumn& Column = *ColumnRef;
230 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
231 Вызывает Column.SetDataType(ETableCellDataType::Double)
232 Вызывает Column.SetValueGetter(MakeShared<FActivityColumnValueGetter<DefaultActivityFieldGetterFuncs::GetStartTime>>())
233 Вызывает Column.SetValueFormatter(MakeShared<FDoubleValueFormatterAsTimeAuto>())
234 Вызывает Column.SetValueSorter(MakeShared<FSorterByDoubleValue>(ColumnRef))
235 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
240 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeColumn(FActivityTableColumns::ColumnRequestBackend, LOCTEXT("BackendName", "Backend"), LOCTEXT("BackendTitle", "Backend"), LOCTEXT("BackendDesc", "IoDispatcher Backend that handled the request"), 75.0f);
245 Объявляет — FTableColumn& Column = *ColumnRef;
246 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
247 Вызывает Column.SetDataType(ETableCellDataType::CString)
248 Вызывает Column.SetValueGetter(MakeShared<FActivityColumnValueGetter<DefaultActivityFieldGetterFuncs::GetBackend>>())
249 Вызывает Column.SetValueFormatter(MakeShared<FCStringValueFormatterAsText>())
250 Вызывает Column.SetValueSorter(MakeShared<FSorterByCStringValue>(ColumnRef))
251 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
```

<a id="sym-423148"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::AddDefaultColumns::__anon1ec1f4f30102

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.cpp, строка 112 · function

```
UE::IoStoreInsights::FIoStoreActivityTable::AddDefaultColumns::__anon1ec1f4f30102( FName InColumnName, const FText& InShortName, const FText& InTitleName, const FText& InDescription, float InWidth )
```

Лямбда AST · строки 112–124

```
111 Захват лямбды — [this, &ColumnIndex]
113 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(InColumnName);
114 Вызывает AddColumn(ColumnRef)
116 Объявляет — FTableColumn& Column = *ColumnRef;
117 Вызывает Column.SetIndex(ColumnIndex++)
118 Вызывает Column.SetShortName(InShortName)
119 Вызывает Column.SetTitleName(InTitleName)
120 Вызывает Column.SetDescription(InDescription)
121 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
122 Вызывает Column.SetInitialWidth(InWidth)
123 Возвращает ColumnRef
```

<a id="sym-423149"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::~FIoStoreActivityTable

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.h, строка 31 · prototype

```
UE::IoStoreInsights::FIoStoreActivityTable::~FIoStoreActivityTable()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423150"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::Reset

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.h, строка 33 · prototype

```
void UE::IoStoreInsights::FIoStoreActivityTable::Reset()
```

[Разбор связанной реализации](symbols-0424.md#sym-423146)

<a id="sym-423151"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::GetActivities

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.h, строка 35 · function

```
TArray<const FIoStoreActivity * > & UE::IoStoreInsights::FIoStoreActivityTable::GetActivities()
```

Границы Ctags · строки 35–35

```
35 Возвращает Activities
```

<a id="sym-423152"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::GetActivities

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.h, строка 36 · function

```
const TArray<const FIoStoreActivity * > & UE::IoStoreInsights::FIoStoreActivityTable::GetActivities() const
```

Границы Ctags · строки 36–36

```
36 Возвращает Activities
```

<a id="sym-423153"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::IsValidRowIndex

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.h, строка 38 · function

```
bool UE::IoStoreInsights::FIoStoreActivityTable::IsValidRowIndex(int32 InIndex) const
```

Возвращает результат Activities.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает Activities.IsValidIndex(InIndex)
```

<a id="sym-423154"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::GetActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.h, строка 39 · function

```
const FIoStoreActivity * UE::IoStoreInsights::FIoStoreActivityTable::GetActivity(int32 InIndex) const
```

AST · строки 39–39

```
39 Возвращает IsValidRowIndex(InIndex) ? Activities[InIndex] : nullptr
```

<a id="sym-423155"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::GetActivityChecked

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.h, строка 40 · function

```
const FIoStoreActivity * UE::IoStoreInsights::FIoStoreActivityTable::GetActivityChecked(int32 InIndex) const
```

AST · строки 40–40

```
40 Вызывает check(IsValidRowIndex(InIndex))
40 Возвращает Activities[InIndex]
```

<a id="sym-423156"></a>

## UE::IoStoreInsights::FIoStoreActivityTable::AddDefaultColumns

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTable.h, строка 43 · prototype

```
void UE::IoStoreInsights::FIoStoreActivityTable::AddDefaultColumns()
```

[Разбор связанной реализации](symbols-0424.md#sym-423147)

<a id="sym-423157"></a>

## UE::IoStoreInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTableTreeNode.cpp, строка 8 · function

```
UE::IoStoreInsights::INSIGHTS_IMPLEMENT_RTTI(FIoStoreActivityNode) const
```

Границы Ctags · строки 8–13

```
12 Возвращает FText::FromString(FString::Printf(TEXT("request_%u"), RequestIndex))
```

<a id="sym-423158"></a>

## UE::IoStoreInsights::FIoStoreActivityNode::FIoStoreActivityNode

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTableTreeNode.h, строка 33 · function

```
UE::IoStoreInsights::FIoStoreActivityNode::FIoStoreActivityNode(TWeakPtr<FIoStoreActivityTable> InParentTable,int32 InRowIndex,uint32 InRequestIndex)
```

AST · строки 33–37

```
34 Инициализирует — : UE::Insights::FTableTreeNode(InParentTable, InRowIndex) , RequestIndex(InRequestIndex)
36 Пустое тело функции.
```

<a id="sym-423159"></a>

## UE::IoStoreInsights::FIoStoreActivityNode::GetDisplayName

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTableTreeNode.h, строка 39 · prototype

```
const FText UE::IoStoreInsights::FIoStoreActivityNode::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-423160"></a>

## UE::IoStoreInsights::FIoStoreActivityNode::GetActivityTableChecked

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTableTreeNode.h, строка 41 · function

```
FIoStoreActivityTable & UE::IoStoreInsights::FIoStoreActivityNode::GetActivityTableChecked() const
```

Границы Ctags · строки 41–46

```
43 Объявляет — const TSharedPtr<UE::Insights::FTable>& TablePin = GetParentTable().Pin();
44 Вызывает check(TablePin.IsValid())
45 Возвращает *StaticCastSharedPtr<FIoStoreActivityTable>(TablePin)
```

<a id="sym-423161"></a>

## UE::IoStoreInsights::FIoStoreActivityNode::IsValidActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTableTreeNode.h, строка 48 · function

```
bool UE::IoStoreInsights::FIoStoreActivityNode::IsValidActivity() const
```

AST · строки 48–48

```
48 Возвращает GetActivityTableChecked().IsValidRowIndex(GetRowIndex())
```

<a id="sym-423162"></a>

## UE::IoStoreInsights::FIoStoreActivityNode::GetActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTableTreeNode.h, строка 49 · function

```
const FIoStoreActivity * UE::IoStoreInsights::FIoStoreActivityNode::GetActivity() const
```

AST · строки 49–49

```
49 Возвращает GetActivityTableChecked().GetActivity(GetRowIndex())
```

<a id="sym-423163"></a>

## UE::IoStoreInsights::FIoStoreActivityNode::GetActivityChecked

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreActivityTableTreeNode.h, строка 50 · function

```
const FIoStoreActivity * UE::IoStoreInsights::FIoStoreActivityNode::GetActivityChecked() const
```

AST · строки 50–50

```
50 Возвращает GetActivityTableChecked().GetActivityChecked(GetRowIndex())
```

<a id="sym-423164"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 22 · function

```
void UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick(const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 22–198

```
25 Если (AnalysisSession != &InAnalysisSession)
27   Записывает в AnalysisSession значение &InAnalysisSession
28   Записывает в bForceIoEventsUpdate значение true
32 Если (bForceIoEventsUpdate)
34   Записывает в bForceIoEventsUpdate значение false
36   Объявляет — Insights::FStopwatch Stopwatch;
39   Вызывает Stopwatch.Start()
40   Вызывает AllIoEvents.Reset()
41   Объявляет — TArray<TSharedPtr<FIoStoreRequestState>> RequestStates;
43   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(InAnalysisSession);
44   Объявляет — const IIoStoreInsightsProvider* IoStoreActivityProvider = InAnalysisSession.ReadProvider<IIoStoreInsightsProvider>(FIoStoreInsightsProvider::ProviderName);
46   Вызывает IoStoreActivityProvider->EnumerateIoStoreRequests([this, IoStoreActivityProvider, &RequestStates](const FIoStoreRequest& IoStoreRequest, const IIoStoreInsightsProvider::Timeline& Timeline) { TSharedPtr<FIoStoreRequestState> RequestState = RequestStates.Add_GetRef(MakeShared<FIoStoreRequestState>()); RequestState->IoStoreRequestIndex = IoStoreRequest.IoStoreRequestIndex; RequestState->StartTime = +std::numeric_limits<double>::infinity(); RequestState->EndTime = -std::numeric_limits<double>::infinity(); RequestState->MaxConcurrentEvents = 0; RequestState->StartingDepth = 0; TArray<double> ConcurrentEvents; Timeline.EnumerateEvents(-std::numeric_limits<double>::infinity(), +std::numeric_limits<double>::infinity(), [this, &RequestState, &IoStoreRequest, &Timeline, &ConcurrentEvents, IoStoreActivityProvider](double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity) { // view is easier to read with just read events, but some people may want to see how long a request has been waiting for if (bShowOnlyReadEvents && IoStoreActivity->ActivityType != EIoStoreActivityType::Request_Read) { return TraceServices::EEventEnumerate::Continue; } // events should be ordered by start time, but RequestState->StartTime may not be initialized ensure(RequestState->StartTime == +std::numeric_limits<double>::infinity() || EventStartTime >= RequestState->StartTime); if (EventStartTime < RequestState->StartTime) { RequestState->StartTime = EventStartTime; } if (EventEndTime > RequestState->EndTime) { RequestState->EndTime = EventEndTime; } uint32 LocalDepth = MAX_uint32; for (int32 i = 0; i < ConcurrentEvents.Num(); ++i) { if (EventStartTime >= ConcurrentEvents[i]) { LocalDepth = i; ConcurrentEvents[i] = EventEndTime; break; } } if (LocalDepth == MAX_uint32) { LocalDepth = ConcurrentEvents.Num(); ConcurrentEvents.Add(EventEndTime); RequestState->MaxConcurrentEvents = ConcurrentEvents.Num(); } // slightly hacky: This becomes FIoStoreTimingEvent::Type so you can double-click on an event and see every IoStore event related to the same pacakge/bulk data (via FIoStoreInsightsTrack::BuildFilteredDrawState) uint64 TimingEventType = HashCombine( PointerHash(IoStoreRequest.PackageName), PointerHash(IoStoreRequest.ExtraTag)); TimingEventType = HashCombine(TimingEventType, IoStoreRequest.PackageId); uint32 Type = ((uint32)IoStoreActivity->ActivityType & 0x0F) | (IoStoreActivity->Failed ? 0x80 : 0); AllIoEvents.Add(FIoStoreEventState{ RequestState, EventStartTime, EventEndTime, IoStoreActivity->ActualSize, IoStoreActivity->BackendName, TimingEventType, LocalDepth, Type }); return TraceServices::EEventEnumerate::Continue; }); return true; })
106   Вызывает Stopwatch.Stop()
107   Объявляет — double EnumeratedTime = Stopwatch.GetAccumulatedTime();
108   Если (EnumeratedTime > 0.01)
110     Вызывает UE_LOGF(LogTimingProfiler, Verbose, "[IO] Enumerated IoStore activities (%d request states, %d events) in %ls.", RequestStates.Num(), AllIoEvents.Num(), *Insights::FormatTimeAuto(EnumeratedTime))
114   Вызывает Stopwatch.Restart()
115   Вызывает RequestStates.Sort([](const TSharedPtr<FIoStoreRequestState>& A, const TSharedPtr<FIoStoreRequestState>& B) { return A->StartTime < B->StartTime; })
116   Вызывает AllIoEvents.Sort([](const FIoStoreEventState& A, const FIoStoreEventState& B) { return A.StartTime < B.StartTime; })
117   Вызывает Stopwatch.Stop()
118   Объявляет — double SortTime = Stopwatch.GetAccumulatedTime();
119   Если (SortTime > 0.01)
121     Вызывает UE_LOGF(LogTimingProfiler, Verbose, "[IO] Sorted IoStore activities (%d request states, %d events) in %ls.", RequestStates.Num(), AllIoEvents.Num(), *Insights::FormatTimeAuto(SortTime))
125   Если (RequestStates.Num() > 0)
127     Операция — struct FLane { double EndTime = 0.0f; }
131     Объявляет — TArray<FLane> Lanes;
133     Вызывает Stopwatch.Restart()
134     Перебор — for (const TSharedPtr<FIoStoreRequestState>& IoStoreActivityPtr : RequestStates)
136       Объявляет — FIoStoreRequestState& RequestState = *IoStoreActivityPtr;
139       Объявляет — int32 Depth = 0;
140       Цикл с условием — while (Depth < Lanes.Num())
142         Объявляет — bool bOverlap = false;
143         Цикл — for (int32 LocalDepth = 0; LocalDepth < RequestState.MaxConcurrentEvents; ++LocalDepth)
145           Если (Depth + LocalDepth >= Lanes.Num())
147             Выходит из ближайшего цикла или switch — break;
149           Объявляет — const FLane& Lane = Lanes[Depth + LocalDepth];
150           Если (RequestState.StartTime < Lane.EndTime)
152             Записывает в bOverlap значение true
153             Обновляет Depth операцией += с LocalDepth
154             Выходит из ближайшего цикла или switch — break;
157         Если (!bOverlap)
159           Выходит из ближайшего цикла или switch — break;
161         Операция — ++Depth
164       Объявляет — int32 NewLaneNum = Depth + RequestState.MaxConcurrentEvents;
166       Если (NewLaneNum > MaxLanes)
169         Записывает в RequestState.StartingDepth значение MaxLanes - RequestState.MaxConcurrentEvents
171       Иначе
173         Если (NewLaneNum > Lanes.Num())
175           Вызывает Lanes.AddDefaulted(NewLaneNum - Lanes.Num())
178         Записывает в RequestState.StartingDepth значение Depth
179         Цикл — for (int32 LocalDepth = 0; LocalDepth < RequestState.MaxConcurrentEvents; ++LocalDepth)
181           Записывает в Lanes[Depth + LocalDepth].EndTime значение RequestState.EndTime
185     Вызывает Stopwatch.Stop()
186     Вызывает UE_LOGF(LogTimingProfiler, Verbose, "[IO] Computed layout for IoStore activities in %ls.", *Insights::FormatTimeAuto(Stopwatch.GetAccumulatedTime()))
188     Вызывает Stopwatch.Restart()
189     Перебор — for (FIoStoreEventState& Event : AllIoEvents)
191       Обновляет Event.Depth операцией += с Event.RequestState->StartingDepth
192       Вызывает ensure(Event.Depth < MaxLanes)
194     Вызывает Stopwatch.Stop()
195     Вызывает UE_LOGF(LogTimingProfiler, Verbose, "[IO] Updated depth for events in %ls.", *Insights::FormatTimeAuto(Stopwatch.GetAccumulatedTime()))
```

<a id="sym-423165"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick::__anonbb964f290102

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 47 · function

```
UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick::__anonbb964f290102(const FIoStoreRequest& IoStoreRequest, const IIoStoreInsightsProvider::Timeline& Timeline)
```

Лямбда AST · строки 47–104

```
46 Захват лямбды — [this, IoStoreActivityProvider, &RequestStates]
48 Объявляет — TSharedPtr<FIoStoreRequestState> RequestState = RequestStates.Add_GetRef(MakeShared<FIoStoreRequestState>());
49 Записывает в RequestState->IoStoreRequestIndex значение IoStoreRequest.IoStoreRequestIndex
50 Записывает в RequestState->StartTime значение +std::numeric_limits<double>::infinity()
51 Записывает в RequestState->EndTime значение -std::numeric_limits<double>::infinity()
52 Записывает в RequestState->MaxConcurrentEvents значение 0
53 Записывает в RequestState->StartingDepth значение 0
55 Объявляет — TArray<double> ConcurrentEvents;
56 Вызывает Timeline.EnumerateEvents(-std::numeric_limits<double>::infinity(), +std::numeric_limits<double>::infinity(), [this, &RequestState, &IoStoreRequest, &Timeline, &ConcurrentEvents, IoStoreActivityProvider](double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity) { // view is easier to read with just read events, but some people may want to see how long a request has been waiting for if (bShowOnlyReadEvents && IoStoreActivity->ActivityType != EIoStoreActivityType::Request_Read) { return TraceServices::EEventEnumerate::Continue; } // events should be ordered by start time, but RequestState->StartTime may not be initialized ensure(RequestState->StartTime == +std::numeric_limits<double>::infinity() || EventStartTime >= RequestState->StartTime); if (EventStartTime < RequestState->StartTime) { RequestState->StartTime = EventStartTime; } if (EventEndTime > RequestState->EndTime) { RequestState->EndTime = EventEndTime; } uint32 LocalDepth = MAX_uint32; for (int32 i = 0; i < ConcurrentEvents.Num(); ++i) { if (EventStartTime >= ConcurrentEvents[i]) { LocalDepth = i; ConcurrentEvents[i] = EventEndTime; break; } } if (LocalDepth == MAX_uint32) { LocalDepth = ConcurrentEvents.Num(); ConcurrentEvents.Add(EventEndTime); RequestState->MaxConcurrentEvents = ConcurrentEvents.Num(); } // slightly hacky: This becomes FIoStoreTimingEvent::Type so you can double-click on an event and see every IoStore event related to the same pacakge/bulk data (via FIoStoreInsightsTrack::BuildFilteredDrawState) uint64 TimingEventType = HashCombine( PointerHash(IoStoreRequest.PackageName), PointerHash(IoStoreRequest.ExtraTag)); TimingEventType = HashCombine(TimingEventType, IoStoreRequest.PackageId); uint32 Type = ((uint32)IoStoreActivity->ActivityType & 0x0F) | (IoStoreActivity->Failed ? 0x80 : 0); AllIoEvents.Add(FIoStoreEventState{ RequestState, EventStartTime, EventEndTime, IoStoreActivity->ActualSize, IoStoreActivity->BackendName, TimingEventType, LocalDepth, Type }); return TraceServices::EEventEnumerate::Continue; })
103 Возвращает true
```

<a id="sym-423166"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick::__anonbb964f290102::__anonbb964f290202

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 58 · function

```
UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick::__anonbb964f290102::__anonbb964f290202(double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity)
```

Лямбда AST · строки 58–101

```
57 Захват лямбды — [this, &RequestState, &IoStoreRequest, &Timeline, &ConcurrentEvents, IoStoreActivityProvider]
60 Если (bShowOnlyReadEvents && IoStoreActivity->ActivityType != EIoStoreActivityType::Request_Read)
62   Возвращает TraceServices::EEventEnumerate::Continue
66 Вызывает ensure(RequestState->StartTime == +std::numeric_limits<double>::infinity() || EventStartTime >= RequestState->StartTime)
67 Если (EventStartTime < RequestState->StartTime)
69   Записывает в RequestState->StartTime значение EventStartTime
71 Если (EventEndTime > RequestState->EndTime)
73   Записывает в RequestState->EndTime значение EventEndTime
76 Объявляет — uint32 LocalDepth = MAX_uint32;
77 Цикл — for (int32 i = 0; i < ConcurrentEvents.Num(); ++i)
79   Если (EventStartTime >= ConcurrentEvents[i])
81     Записывает в LocalDepth значение i
82     Записывает в ConcurrentEvents[i] значение EventEndTime
83     Выходит из ближайшего цикла или switch — break;
86 Если (LocalDepth == MAX_uint32)
88   Записывает в LocalDepth значение ConcurrentEvents.Num()
89   Вызывает ConcurrentEvents.Add(EventEndTime)
90   Записывает в RequestState->MaxConcurrentEvents значение ConcurrentEvents.Num()
95 Объявляет — uint64 TimingEventType = HashCombine( PointerHash(IoStoreRequest.PackageName), PointerHash(IoStoreRequest.ExtraTag));
96 Записывает в TimingEventType значение HashCombine(TimingEventType, IoStoreRequest.PackageId)
98 Объявляет — uint32 Type = ((uint32)IoStoreActivity->ActivityType & 0x0F) | (IoStoreActivity->Failed ? 0x80 : 0);
99 Вызывает AllIoEvents.Add(FIoStoreEventState{ RequestState, EventStartTime, EventEndTime, IoStoreActivity->ActualSize, IoStoreActivity->BackendName, TimingEventType, LocalDepth, Type })
100 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-423167"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick::__anonbb964f290302

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 115 · function

```
UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick::__anonbb964f290302(const TSharedPtr<FIoStoreRequestState>& A, const TSharedPtr<FIoStoreRequestState>& B)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Возвращает A->StartTime < B->StartTime
```

<a id="sym-423168"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick::__anonbb964f290402

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 116 · function

```
UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick::__anonbb964f290402(const FIoStoreEventState& A, const FIoStoreEventState& B)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает A.StartTime < B.StartTime
```

<a id="sym-423169"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::OnBeginSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 207 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::OnBeginSession(Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 207–214

```
209 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
210 Если (PerSessionData == nullptr)
212   Записывает в PerSessionData значение &PerSessionDataMap.Add(&InSession)
```

<a id="sym-423170"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::OnEndSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 218 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::OnEndSession(Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 218–237

```
220 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
221 Если (PerSessionData != nullptr)
223   Если (PerSessionData->IoStoreActivityTrack.IsValid())
225     Вызывает InSession.RemoveScrollableTrack(PerSessionData->IoStoreActivityTrack)
226     Вызывает PerSessionData->IoStoreActivityTrack.Reset()
229   Вызывает PerSessionDataMap.Remove(&InSession)
232 Объявляет — const bool bInvoke = false;
233 Если (TSharedPtr<SIoStoreAnalysisTab> AnalysisView = FIoStoreInsightsModule::Get().GetIoStoreAnalysisViewTab(bInvoke))
235   Вызывает AnalysisView->SetSession(nullptr, nullptr, nullptr)
```

<a id="sym-423171"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::Tick

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 241 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::Tick(Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 241–291

```
243 Объявляет — bool bRequestUpdate = false;
247 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(InAnalysisSession);
248 Объявляет — double SessionDuration = InAnalysisSession.GetDurationSeconds();
249 Объявляет — bool bAnalysisComplete = InAnalysisSession.IsAnalysisComplete();
250 Если ((bAnalysisComplete && !bWasAnalysisComplete) || (SessionDuration - PreviousAnalysisSessionDuration) > 0.25f)
252   Записывает в PreviousAnalysisSessionDuration значение SessionDuration
253   Записывает в bWasAnalysisComplete значение bAnalysisComplete
254   Записывает в bRequestUpdate значение true
259 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
260 Если (PerSessionData != nullptr)
263   Если (!PerSessionData->IoStoreActivityTrack.IsValid())
265     Записывает в PerSessionData->IoStoreActivityTrack значение MakeShared<FIoStoreInsightsTrack>(SharedState)
266     Вызывает PerSessionData->IoStoreActivityTrack->SetOrder(FTimingTrackOrder::Last)
267     Вызывает PerSessionData->IoStoreActivityTrack->SetVisibilityFlag(false)
268     Вызывает InSession.AddScrollableTrack(PerSessionData->IoStoreActivityTrack)
272   Обновляет bRequestUpdate операцией |= с PerSessionData->IoStoreActivityTrack->IsDirty() && PerSessionData->IoStoreActivityTrack->IsVisible()
277 Если (bRequestUpdate)
279   Вызывает SharedState.RequestUpdate()
282 Вызывает SharedState.Tick(InAnalysisSession)
285 Объявляет — const bool bInvoke = false;
286 Если (TSharedPtr<SIoStoreAnalysisTab> AnalysisView = FIoStoreInsightsModule::Get().GetIoStoreAnalysisViewTab(bInvoke))
288   Вызывает AnalysisView->SetSession(&InSession, &InAnalysisSession, &SharedState)
```

<a id="sym-423172"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::ExtendOtherTracksFilterMenu

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 295 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::ExtendOtherTracksFilterMenu(Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 295–331

```
297 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
298 Если (PerSessionData != nullptr)
301   Вызывает InMenuBuilder.BeginSection("IoStore Activity", LOCTEXT("ContextMenu_Section_IoStoreActivity", "IoStore Activity"))
303   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_Item_IoStoreActivityTrack", "IoStore Activity Track"), LOCTEXT("ContextMenu_Item_IoStoreActivityTrackTip", "Shows/hides the IoStore activity track"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FIoStoreInsightsTimingViewExtender::ToggleActivityTrackVisibility, PerSessionData->IoStoreActivityTrack), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FIoStoreInsightsTimingViewExtender::IsIoStoreActivityTrackVisible, PerSessionData->IoStoreActivityTrack) ), NAME_None, EUserInterfaceActionType::ToggleButton)
315   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_Item_IoStoreShowAllEvents", "Only Reads (IoStore Activity Track)"), LOCTEXT("ContextMenu_Item_IoStoreShowAllEventsTip", "Shows/hides all IoStore events"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(&SharedState, &FIoStoreInsightsViewSharedState::ToggleShowOnlyReadEvents), FCanExecuteAction(), FIsActionChecked::CreateRaw(&SharedState, &FIoStoreInsightsViewSharedState::IsShowingOnlyReadEvents) ), NAME_None, EUserInterfaceActionType::ToggleButton)
328   Вызывает InMenuBuilder.EndSection()
```

<a id="sym-423173"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::IsIoStoreActivityTrackVisible

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 335 · function

```
bool UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::IsIoStoreActivityTrackVisible(TSharedPtr<FIoStoreInsightsTrack> IoStoreActivityTrack) const
```

AST · строки 335–338

```
337 Возвращает IoStoreActivityTrack && IoStoreActivityTrack->IsVisible()
```

<a id="sym-423174"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::ToggleActivityTrackVisibility

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.cpp, строка 342 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::ToggleActivityTrackVisibility(TSharedPtr<FIoStoreInsightsTrack> IoStoreActivityTrack)
```

AST · строки 342–354

```
344 Если (IoStoreActivityTrack.IsValid())
346   Вызывает IoStoreActivityTrack->ToggleVisibility()
349 Объявляет — const bool bIsActivityTrackVisible = IsIoStoreActivityTrackVisible(IoStoreActivityTrack);
350 Если (bIsActivityTrackVisible)
352   Вызывает SharedState.RequestUpdate()
```

<a id="sym-423175"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 47 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsViewSharedState::Tick(const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423164)

<a id="sym-423176"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::GetAnalysisSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 49 · function

```
const TraceServices::IAnalysisSession & UE::IoStoreInsights::FIoStoreInsightsViewSharedState::GetAnalysisSession() const
```

Границы Ctags · строки 49–49

```
49 Возвращает *AnalysisSession
```

<a id="sym-423177"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::GetAllEvents

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 50 · function

```
const TArray<FIoStoreEventState> & UE::IoStoreInsights::FIoStoreInsightsViewSharedState::GetAllEvents() const
```

Границы Ctags · строки 50–50

```
50 Возвращает AllIoEvents
```

<a id="sym-423178"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::RequestUpdate

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 52 · function

```
void UE::IoStoreInsights::FIoStoreInsightsViewSharedState::RequestUpdate()
```

Выполняет присваивание bForceIoEventsUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в bForceIoEventsUpdate значение true
```

<a id="sym-423179"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::IsShowingOnlyReadEvents

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 54 · function

```
bool UE::IoStoreInsights::FIoStoreInsightsViewSharedState::IsShowingOnlyReadEvents() const
```

AST · строки 54–54

```
54 Возвращает bShowOnlyReadEvents
```

<a id="sym-423180"></a>

## UE::IoStoreInsights::FIoStoreInsightsViewSharedState::ToggleShowOnlyReadEvents

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 55 · function

```
void UE::IoStoreInsights::FIoStoreInsightsViewSharedState::ToggleShowOnlyReadEvents()
```

AST · строки 55–55

```
55 Записывает в bShowOnlyReadEvents значение !bShowOnlyReadEvents
55 Вызывает RequestUpdate()
```

<a id="sym-423181"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::OnBeginSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 69 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::OnBeginSession(Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423169)

<a id="sym-423182"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::OnEndSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 70 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::OnEndSession(Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423170)

<a id="sym-423183"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::Tick

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 71 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::Tick(Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423171)

<a id="sym-423184"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::ExtendOtherTracksFilterMenu

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 72 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::ExtendOtherTracksFilterMenu(Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0424.md#sym-423172)

<a id="sym-423185"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::IsIoStoreActivityTrackVisible

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 75 · prototype

```
bool UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::IsIoStoreActivityTrackVisible(TSharedPtr<FIoStoreInsightsTrack> IoStoreActivityTrack) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423173)

<a id="sym-423186"></a>

## UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::ToggleActivityTrackVisibility

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTimingViewExtender.h, строка 76 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTimingViewExtender::ToggleActivityTrackVisibility(TSharedPtr<FIoStoreInsightsTrack> IoStoreActivityTrack)
```

[Разбор связанной реализации](symbols-0424.md#sym-423174)

<a id="sym-423187"></a>

## UE::IoStoreInsights::FIoStoreTimingEvent::FIoStoreTimingEvent

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 19 · function

```
UE::IoStoreInsights::FIoStoreTimingEvent::FIoStoreTimingEvent(const TSharedRef<const FIoStoreInsightsTrack> InTrack,double InStartTime,double InEndTime,uint32 InDepth,const FIoStoreEventState & InEventState)
```

AST · строки 19–20

```
20 Инициализирует — : FTimingEvent(InTrack, InStartTime, InEndTime, InDepth, InEventState.TimingEventType)
20 Пустое тело функции.
```

<a id="sym-423188"></a>

## UE::IoStoreInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 23 · function

```
UE::IoStoreInsights::INSIGHTS_IMPLEMENT_RTTI(FIoStoreTimingEvent)
```

Границы Ctags · строки 23–33

```
32 Пустое тело функции.
```

<a id="sym-423189"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::InitTooltip

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 36 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 36–134

```
38 Вызывает InOutTooltip.ResetContent()
40 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FIoStoreTimingEvent>())
42   Объявляет — const FIoStoreTimingEvent& TooltipEvent = InTooltipEvent.As<FIoStoreTimingEvent>();
44   Объявляет — auto MatchEvent = [this, &TooltipEvent](double InStartTime, double InEndTime, uint32 InDepth) { return InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime(); };
51   Объявляет — FTimingEventSearchParameters SearchParameters(TooltipEvent.GetStartTime(), TooltipEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch, MatchEvent);
52   Вызывает FindIoStoreEvent(SearchParameters, [this, &InOutTooltip, &TooltipEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoStoreEventState& InEvent) { const IIoStoreInsightsProvider* IoStoreActivityProvider = SharedState.GetAnalysisSession().ReadProvider<IIoStoreInsightsProvider>(FIoStoreInsightsProvider::ProviderName); const FIoStoreRequest& IoStoreRequest = IoStoreActivityProvider->GetIoStoreRequest(InEvent.RequestState->IoStoreRequestIndex); const EIoStoreActivityType ActivityType = static_cast<EIoStoreActivityType>(InEvent.Type & 0x0F); const bool bHasFailed = ((InEvent.Type & 0xF0) != 0); // prepare tooltip title FString TypeStr; uint32 TypeColor; if (bHasFailed) { TypeStr = TEXT("Failed "); TypeStr += LexToString(ActivityType); TypeColor = 0xFFFF3333; } else { TypeStr = LexToString(ActivityType); TypeColor = GetIoStoreActivityTypeColor(ActivityType); } FLinearColor TypeLinearColor = FLinearColor(FColor(TypeColor)); TypeLinearColor.R *= 2.0f; TypeLinearColor.G *= 2.0f; TypeLinearColor.B *= 2.0f; InOutTooltip.AddTitle(TypeStr, TypeLinearColor); // add tooltip fields const double Duration = InEvent.EndTime - InEvent.StartTime; InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), Insights::FormatTimeAuto(Duration)); if (*IoStoreRequest.PackageName) { InOutTooltip.AddNameValueTextLine(TEXT("Package:"), IoStoreRequest.PackageName); } if (*IoStoreRequest.ExtraTag) { InOutTooltip.AddNameValueTextLine(TEXT("Tag:"), IoStoreRequest.ExtraTag); } InOutTooltip.AddNameValueTextLine(TEXT("Chunk Type:"), LexToString((EIoChunkType)IoStoreRequest.ChunkType) ); InOutTooltip.AddNameValueTextLine(TEXT("Chunk Id Hash:"), *FString::Printf(TEXT("0x%X"), IoStoreRequest.ChunkIdHash ) ); InOutTooltip.AddNameValueTextLine(TEXT("Offset:"), FText::AsNumber(IoStoreRequest.Offset).ToString() + TEXT(" bytes")); if (ActivityType == EIoStoreActivityType::Request_Read) { if (IoStoreRequest.Size != std::numeric_limits<uint64>::max() && IoStoreRequest.Size != InEvent.ActualSize) { InOutTooltip.AddNameValueTextLine(TEXT("Size:"), FText::AsNumber(IoStoreRequest.Size).ToString() + TEXT(" bytes")); } InOutTooltip.AddNameValueTextLine(TEXT("Result Size:"), FText::AsNumber(InEvent.ActualSize).ToString() + TEXT(" bytes")); InOutTooltip.AddNameValueTextLine(TEXT("Backend:"), InEvent.BackendName); } else { InOutTooltip.AddNameValueTextLine(TEXT("Requested Size:"), IoStoreRequest.Size != std::numeric_limits<uint64>::max() ? (FText::AsNumber(IoStoreRequest.Size).ToString() + TEXT(" bytes")) : TEXT("(all available data)") ); } // potentially add a callstack at the very bottom static const bool bAlwaysShowCallstack = false; // @todo: put on the right-click menu if (bAlwaysShowCallstack || (*IoStoreRequest.PackageName == '\0' && *IoStoreRequest.ExtraTag == '\0')) // only show callstack if there's no package or custom tag { // package id may be useful for debugging where the missing tag is if (IoStoreRequest.PackageId != 0) { InOutTooltip.AddNameValueTextLine(TEXT("Package Id:"), FString::Printf(TEXT("0x%llX"), IoStoreRequest.PackageId)); } // append the callstack const TraceServices::ICallstacksProvider* CallstacksProvider = SharedState.GetAnalysisSession().ReadProvider<TraceServices::ICallstacksProvider>(TraceServices::GetCallstacksProviderName()); const TraceServices::FCallstack* Callstack = (IoStoreRequest.CallstackId && CallstacksProvider) ? CallstacksProvider->GetCallstack(IoStoreRequest.CallstackId) : nullptr; if (Callstack) { InOutTooltip.AddTextLine(TEXT(""), FTooltipDrawState::DefaultNameColor); for (uint8 CallstackFrame = 0; CallstackFrame < Callstack->Num(); CallstackFrame++) { InOutTooltip.AddTextLine(Callstack->Name(CallstackFrame), FTooltipDrawState::DefaultNameColor); } } } InOutTooltip.UpdateLayout(); })
```

<a id="sym-423190"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::InitTooltip::__anonf7a0f0bc0102

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 45 · function

```
UE::IoStoreInsights::FIoStoreInsightsTrack::InitTooltip::__anonf7a0f0bc0102(double InStartTime, double InEndTime, uint32 InDepth)
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — [this, &TooltipEvent]
46 Возвращает InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime()
```

<a id="sym-423191"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::InitTooltip::__anonf7a0f0bc0202

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 53 · function

```
UE::IoStoreInsights::FIoStoreInsightsTrack::InitTooltip::__anonf7a0f0bc0202(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoStoreEventState& InEvent)
```

Лямбда AST · строки 53–132

```
52 Захват лямбды — [this, &InOutTooltip, &TooltipEvent]
54 Объявляет — const IIoStoreInsightsProvider* IoStoreActivityProvider = SharedState.GetAnalysisSession().ReadProvider<IIoStoreInsightsProvider>(FIoStoreInsightsProvider::ProviderName);
55 Объявляет — const FIoStoreRequest& IoStoreRequest = IoStoreActivityProvider->GetIoStoreRequest(InEvent.RequestState->IoStoreRequestIndex);
56 Объявляет — const EIoStoreActivityType ActivityType = static_cast<EIoStoreActivityType>(InEvent.Type & 0x0F);
57 Объявляет — const bool bHasFailed = ((InEvent.Type & 0xF0) != 0);
60 Объявляет — FString TypeStr;
61 Объявляет — uint32 TypeColor;
62 Если (bHasFailed)
64   Записывает в TypeStr значение TEXT("Failed ")
65   Обновляет TypeStr операцией += с LexToString(ActivityType)
66   Записывает в TypeColor значение 0xFFFF3333
68 Иначе
70   Записывает в TypeStr значение LexToString(ActivityType)
71   Записывает в TypeColor значение GetIoStoreActivityTypeColor(ActivityType)
73 Объявляет — FLinearColor TypeLinearColor = FLinearColor(FColor(TypeColor));
74 Обновляет TypeLinearColor.R операцией *= с 2.0f
75 Обновляет TypeLinearColor.G операцией *= с 2.0f
76 Обновляет TypeLinearColor.B операцией *= с 2.0f
77 Вызывает InOutTooltip.AddTitle(TypeStr, TypeLinearColor)
80 Объявляет — const double Duration = InEvent.EndTime - InEvent.StartTime;
81 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), Insights::FormatTimeAuto(Duration))
83 Если (*IoStoreRequest.PackageName)
85   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Package:"), IoStoreRequest.PackageName)
87 Если (*IoStoreRequest.ExtraTag)
89   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Tag:"), IoStoreRequest.ExtraTag)
91 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Chunk Type:"), LexToString((EIoChunkType)IoStoreRequest.ChunkType) )
92 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Chunk Id Hash:"), *FString::Printf(TEXT("0x%X"), IoStoreRequest.ChunkIdHash ) )
93 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Offset:"), FText::AsNumber(IoStoreRequest.Offset).ToString() + TEXT(" bytes"))
94 Если (ActivityType == EIoStoreActivityType::Request_Read)
96   Если (IoStoreRequest.Size != std::numeric_limits<uint64>::max() && IoStoreRequest.Size != InEvent.ActualSize)
98     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Size:"), FText::AsNumber(IoStoreRequest.Size).ToString() + TEXT(" bytes"))
100   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Result Size:"), FText::AsNumber(InEvent.ActualSize).ToString() + TEXT(" bytes"))
101   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Backend:"), InEvent.BackendName)
103 Иначе
105   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Requested Size:"), IoStoreRequest.Size != std::numeric_limits<uint64>::max() ? (FText::AsNumber(IoStoreRequest.Size).ToString() + TEXT(" bytes")) : TEXT("(all available data)") )
109 Объявляет — static const bool bAlwaysShowCallstack = false;
110 Если (bAlwaysShowCallstack || (*IoStoreRequest.PackageName == '\0' && *IoStoreRequest.ExtraTag == '\0'))
113   Если (IoStoreRequest.PackageId != 0)
115     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Package Id:"), FString::Printf(TEXT("0x%llX"), IoStoreRequest.PackageId))
119   Объявляет — const TraceServices::ICallstacksProvider* CallstacksProvider = SharedState.GetAnalysisSession().ReadProvider<TraceServices::ICallstacksProvider>(TraceServices::GetCallstacksProviderName());
120   Объявляет — const TraceServices::FCallstack* Callstack = (IoStoreRequest.CallstackId && CallstacksProvider) ? CallstacksProvider->GetCallstack(IoStoreRequest.CallstackId) : nullptr;
121   Если (Callstack)
123     Вызывает InOutTooltip.AddTextLine(TEXT(""), FTooltipDrawState::DefaultNameColor)
124     Цикл — for (uint8 CallstackFrame = 0; CallstackFrame < Callstack->Num(); CallstackFrame++)
126       Вызывает InOutTooltip.AddTextLine(Callstack->Name(CallstackFrame), FTooltipDrawState::DefaultNameColor)
131 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-423192"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 138 · function

```
bool UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FIoStoreEventState &)> InFoundPredicate) const
```

AST · строки 138–178

```
140 Возвращает TTimingEventSearch<FIoStoreEventState>::Search( InParameters, // Search... [this](TTimingEventSearch<FIoStoreEventState>::FContext& InContext) { const TArray<FIoStoreEventState>& Events = SharedState.GetAllEvents(); // Events are sorted by start time. // Find the first event with StartTime >= searched EndTime. int32 StartIndex = Algo::LowerBoundBy(Events, InContext.GetParameters().EndTime, [](const FIoStoreEventState& Event) { return Event.StartTime; }); // Start at the last event with StartTime < searched EndTime. for (int32 Index = StartIndex - 1; Index >= 0; --Index) { const FIoStoreEventState& Event = Events[Index]; if (Event.EndTime <= InContext.GetParameters().StartTime || Event.StartTime >= InContext.GetParameters().EndTime) { continue; } InContext.Check(Event.StartTime, Event.EndTime, Event.Depth, Event); if (!InContext.ShouldContinueSearching()) { break; } } }, // Found! [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoStoreEventState& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); })
```

<a id="sym-423193"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent::__anonf7a0f0bc0302

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 145 · function

```
UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent::__anonf7a0f0bc0302(TTimingEventSearch<FIoStoreEventState>::FContext& InContext)
```

Лямбда AST · строки 145–171

```
144 Захват лямбды — [this]
146 Объявляет — const TArray<FIoStoreEventState>& Events = SharedState.GetAllEvents();
150 Объявляет — int32 StartIndex = Algo::LowerBoundBy(Events, InContext.GetParameters().EndTime, [](const FIoStoreEventState& Event) { return Event.StartTime; });
154 Цикл — for (int32 Index = StartIndex - 1; Index >= 0; --Index)
156   Объявляет — const FIoStoreEventState& Event = Events[Index];
158   Если (Event.EndTime <= InContext.GetParameters().StartTime || Event.StartTime >= InContext.GetParameters().EndTime)
161     Переходит к следующей итерации — continue;
164   Вызывает InContext.Check(Event.StartTime, Event.EndTime, Event.Depth, Event)
166   Если (!InContext.ShouldContinueSearching())
168     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-423194"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent::__anonf7a0f0bc0302::__anonf7a0f0bc0402

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 151 · function

```
UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent::__anonf7a0f0bc0302::__anonf7a0f0bc0402(const FIoStoreEventState& Event)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Возвращает Event.StartTime
```

<a id="sym-423195"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent::__anonf7a0f0bc0502

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 175 · function

```
UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent::__anonf7a0f0bc0502(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoStoreEventState& InEvent)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [&InFoundPredicate]
176 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-423196"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::AddIoStoreEventToBuilder

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 182 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTrack::AddIoStoreEventToBuilder(const FIoStoreEventState & Event,ITimingEventsTrackDrawStateBuilder & Builder,const IIoStoreInsightsProvider * IoStoreActivityProvider) const
```

AST · строки 182–226

```
184 Вызывает ensure(Event.Depth < FIoStoreInsightsViewSharedState::MaxLanes)
186 Объявляет — const EIoStoreActivityType ActivityType = static_cast<EIoStoreActivityType>(Event.Type & 0x0F);
187 Объявляет — const bool bHasFailed = ((Event.Type & 0xF0) != 0);
189 Объявляет — uint32 Color;
190 Если (bHasFailed)
192   Записывает в Color значение 0xFFAA0000
194 Иначе
194   Если (ActivityType == EIoStoreActivityType::Request_Read)
196     Записывает в Color значение FTimingEvent::ComputeEventColor(Event.BackendName)
198   Иначе
200     Записывает в Color значение GetIoStoreActivityTypeColor(ActivityType)
203 Вызывает Builder.AddEvent(Event.StartTime, Event.EndTime, Event.Depth, Color, [&Event, ActivityType, bHasFailed, this](float Width) { FString EventName; if (bHasFailed) { EventName += TEXT("Failed "); } EventName += LexToString(ActivityType); const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f; if (Width > MinWidth) { const double Duration = Event.EndTime - Event.StartTime; EventName += TEXT(" ("); EventName += UE::Insights::FormatTimeAuto(Duration); EventName += TEXT(")"); } return EventName; })
```

<a id="sym-423197"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::AddIoStoreEventToBuilder::__anonf7a0f0bc0602

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 205 · function

```
UE::IoStoreInsights::FIoStoreInsightsTrack::AddIoStoreEventToBuilder::__anonf7a0f0bc0602(float Width)
```

Лямбда AST · строки 205–225

```
204 Захват лямбды — [&Event, ActivityType, bHasFailed, this]
206 Объявляет — FString EventName;
208 Если (bHasFailed)
210   Обновляет EventName операцией += с TEXT("Failed ")
213 Обновляет EventName операцией += с LexToString(ActivityType)
215 Объявляет — const float MinWidth = static_cast<float>(EventName.Len()) * 4.0f + 32.0f;
216 Если (Width > MinWidth)
218   Объявляет — const double Duration = Event.EndTime - Event.StartTime;
219   Обновляет EventName операцией += с TEXT(" (")
220   Обновляет EventName операцией += с UE::Insights::FormatTimeAuto(Duration)
221   Обновляет EventName операцией += с TEXT(")")
224 Возвращает EventName
```

<a id="sym-423198"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::BuildDrawState

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 230 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 230–253

```
232 Объявляет — const IIoStoreInsightsProvider* IoStoreActivityProvider = SharedState.GetAnalysisSession().ReadProvider<IIoStoreInsightsProvider>(FIoStoreInsightsProvider::ProviderName);
234 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
236 Перебор — for (const FIoStoreEventState& Event : SharedState.GetAllEvents())
238   Если (Event.EndTime <= Viewport.GetStartTime())
240     Переходит к следующей итерации — continue;
242   Если (Event.StartTime >= Viewport.GetEndTime())
244     Выходит из ближайшего цикла или switch — break;
246   Если (Event.Depth >= FIoStoreInsightsViewSharedState::MaxLanes)
248     Переходит к следующей итерации — continue;
251   Вызывает AddIoStoreEventToBuilder(Event, Builder, IoStoreActivityProvider)
```

<a id="sym-423199"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::BuildFilteredDrawState

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 257 · function

```
void UE::IoStoreInsights::FIoStoreInsightsTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 257–287

```
259 Объявляет — const TSharedPtr<ITimingEventFilter> EventFilterPtr = Context.GetEventFilter();
260 Если (EventFilterPtr.IsValid() && EventFilterPtr->FilterTrack(*this))
262   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
263   Объявляет — const IIoStoreInsightsProvider* IoStoreActivityProvider = SharedState.GetAnalysisSession().ReadProvider<IIoStoreInsightsProvider>(FIoStoreInsightsProvider::ProviderName);
265   Перебор — for (const FIoStoreEventState& Event : SharedState.GetAllEvents())
267     Если (Event.EndTime <= Viewport.GetStartTime())
269       Переходит к следующей итерации — continue;
271     Если (Event.StartTime >= Viewport.GetEndTime())
273       Выходит из ближайшего цикла или switch — break;
275     Если (Event.Depth >= FIoStoreInsightsViewSharedState::MaxLanes)
277       Переходит к следующей итерации — continue;
280     Объявляет — FIoStoreTimingEvent TimingEvent(SharedThis(this), Event.StartTime, Event.EndTime, Event.Depth, Event);
281     Если (EventFilterPtr->FilterEvent(TimingEvent))
283       Вызывает AddIoStoreEventToBuilder(Event, Builder, IoStoreActivityProvider)
```

<a id="sym-423200"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::SearchEvent

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 291 · function

```
const TSharedPtr<const ITimingEvent> UE::IoStoreInsights::FIoStoreInsightsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 291–301

```
293 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
295 Вызывает FindIoStoreEvent(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoStoreEventState& InEventState) { FoundEvent = MakeShared<FIoStoreTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, InEventState); })
300 Возвращает FoundEvent
```

<a id="sym-423201"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::SearchEvent::__anonf7a0f0bc0702

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 296 · function

```
UE::IoStoreInsights::FIoStoreInsightsTrack::SearchEvent::__anonf7a0f0bc0702(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FIoStoreEventState& InEventState)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [this, &FoundEvent]
297 Записывает в FoundEvent значение MakeShared<FIoStoreTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, InEventState)
```

<a id="sym-423202"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::GetIoStoreActivityTypeColor

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.cpp, строка 305 · function

```
uint32 UE::IoStoreInsights::FIoStoreInsightsTrack::GetIoStoreActivityTypeColor(EIoStoreActivityType Type) const
```

AST · строки 305–313

```
307 Выбор ветви — switch(Type)
309   Ветка EIoStoreActivityType::Request_Pending
309     Возвращает 0xFF334433
310   Ветка EIoStoreActivityType::Request_Read
310     Возвращает 0xFF33AA33
312 Возвращает 0x55333333
```

<a id="sym-423203"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::FIoStoreInsightsTrack

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 20 · prototype

```
UE::IoStoreInsights::FIoStoreInsightsTrack::FIoStoreInsightsTrack(FIoStoreInsightsViewSharedState & InSharedState)
```

Реализация для этой записи пока не установлена.

<a id="sym-423204"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::~FIoStoreInsightsTrack

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 21 · prototype

```
UE::IoStoreInsights::FIoStoreInsightsTrack::~FIoStoreInsightsTrack()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423205"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::InitTooltip

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 23 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423189)

<a id="sym-423206"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::BuildDrawState

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 24 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0424.md#sym-423198)

<a id="sym-423207"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::BuildFilteredDrawState

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 25 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0424.md#sym-423199)

<a id="sym-423208"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::SearchEvent

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 26 · prototype

```
const TSharedPtr<const ITimingEvent> UE::IoStoreInsights::FIoStoreInsightsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423200)

<a id="sym-423209"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::AddIoStoreEventToBuilder

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 29 · prototype

```
void UE::IoStoreInsights::FIoStoreInsightsTrack::AddIoStoreEventToBuilder(const FIoStoreEventState & Event,ITimingEventsTrackDrawStateBuilder & Builder,const class IIoStoreInsightsProvider * IoStoreActivityProvider) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423196)

<a id="sym-423210"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 30 · prototype

```
bool UE::IoStoreInsights::FIoStoreInsightsTrack::FindIoStoreEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FIoStoreEventState &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423192)

<a id="sym-423211"></a>

## UE::IoStoreInsights::FIoStoreInsightsTrack::GetIoStoreActivityTypeColor

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/ViewModels/IoStoreInsightsTrack.h, строка 32 · prototype

```
uint32 UE::IoStoreInsights::FIoStoreInsightsTrack::GetIoStoreActivityTypeColor(EIoStoreActivityType Type) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423202)

<a id="sym-423212"></a>

## UE::IoStoreInsights::SActivityTableTreeView::Construct

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.cpp, строка 11 · function

```
void UE::IoStoreInsights::SActivityTableTreeView::Construct(const FArguments & InArgs,TSharedPtr<FIoStoreActivityTable> InTablePtr)
```

AST · строки 11–16

```
13 Вызывает ConstructWidget(InTablePtr)
14 Вызывает CreateGroupings()
15 Вызывает CreateSortings()
```

<a id="sym-423213"></a>

## UE::IoStoreInsights::SActivityTableTreeView::Tick

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.cpp, строка 20 · function

```
void UE::IoStoreInsights::SActivityTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 20–28

```
22 Вызывает STableTreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
24 Если (!bIsUpdateRunning)
26   Вызывает RebuildTree(false)
```

<a id="sym-423214"></a>

## UE::IoStoreInsights::SActivityTableTreeView::RebuildTree

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.cpp, строка 32 · function

```
void UE::IoStoreInsights::SActivityTableTreeView::RebuildTree(bool bResync)
```

AST · строки 32–83

```
34 Если (StartTime > EndTime)
36   Записывает в bRangeDirty значение false
37   Завершает вызов без значения
40 Если (bResync || bRangeDirty)
42   Записывает в bRangeDirty значение false
44   Объявляет — TSharedPtr<FIoStoreActivityTable> ActivityTable = GetActivityTable();
45   Объявляет — TArray<const FIoStoreActivity*>& Activities = ActivityTable->GetActivities();
46   Вызывает Activities.Empty()
47   Вызывает TableRowNodes.Empty()
49   Если (StartTime < EndTime && AnalysisSession != nullptr)
51     Объявляет — const FIoStoreInsightsProvider* Provider = AnalysisSession->ReadProvider<FIoStoreInsightsProvider>(IIoStoreInsightsProvider::ProviderName);
52     Если (Provider)
55       Вызывает Provider->EnumerateIoStoreRequests( [this, &ActivityTable, &Activities] (const FIoStoreRequest& IoStoreRequest, const IIoStoreInsightsProvider::Timeline& Timeline) { Timeline.EnumerateEvents(StartTime, EndTime, [this, &ActivityTable, &Activities] (double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity) { if (IoStoreActivity->ActivityType == EIoStoreActivityType::Request_Read && IoStoreActivity->EndTime > 0 && !IoStoreActivity->Failed) { Activities.Emplace(IoStoreActivity); const uint32 TableRowIndex = Activities.Num() - 1; const uint32 RequestIndex = IoStoreActivity->IoStoreRequest->IoStoreRequestIndex; FActivityNodePtr NodePtr = MakeShared<FIoStoreActivityNode>(ActivityTable, TableRowIndex, RequestIndex); TableRowNodes.Add(NodePtr); } return TraceServices::EEventEnumerate::Continue; }); return true; })
80   Вызывает UpdateTree()
81   Вызывает TreeView->RebuildList()
```

<a id="sym-423215"></a>

## UE::IoStoreInsights::SActivityTableTreeView::RebuildTree::__anond3664bc90102

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.cpp, строка 58 · function

```
UE::IoStoreInsights::SActivityTableTreeView::RebuildTree::__anond3664bc90102(const FIoStoreRequest& IoStoreRequest, const IIoStoreInsightsProvider::Timeline& Timeline)
```

Лямбда AST · строки 58–76

```
56 Захват лямбды — [this, &ActivityTable, &Activities]
59 Вызывает Timeline.EnumerateEvents(StartTime, EndTime, [this, &ActivityTable, &Activities] (double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity) { if (IoStoreActivity->ActivityType == EIoStoreActivityType::Request_Read && IoStoreActivity->EndTime > 0 && !IoStoreActivity->Failed) { Activities.Emplace(IoStoreActivity); const uint32 TableRowIndex = Activities.Num() - 1; const uint32 RequestIndex = IoStoreActivity->IoStoreRequest->IoStoreRequestIndex; FActivityNodePtr NodePtr = MakeShared<FIoStoreActivityNode>(ActivityTable, TableRowIndex, RequestIndex); TableRowNodes.Add(NodePtr); } return TraceServices::EEventEnumerate::Continue; })
75 Возвращает true
```

<a id="sym-423216"></a>

## UE::IoStoreInsights::SActivityTableTreeView::RebuildTree::__anond3664bc90102::__anond3664bc90202

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.cpp, строка 62 · function

```
UE::IoStoreInsights::SActivityTableTreeView::RebuildTree::__anond3664bc90102::__anond3664bc90202(double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity)
```

Лямбда AST · строки 62–73

```
60 Захват лямбды — [this, &ActivityTable, &Activities]
63 Если (IoStoreActivity->ActivityType == EIoStoreActivityType::Request_Read && IoStoreActivity->EndTime > 0 && !IoStoreActivity->Failed)
65   Вызывает Activities.Emplace(IoStoreActivity)
66   Объявляет — const uint32 TableRowIndex = Activities.Num() - 1;
67   Объявляет — const uint32 RequestIndex = IoStoreActivity->IoStoreRequest->IoStoreRequestIndex;
68   Объявляет — FActivityNodePtr NodePtr = MakeShared<FIoStoreActivityNode>(ActivityTable, TableRowIndex, RequestIndex);
69   Вызывает TableRowNodes.Add(NodePtr)
72 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-423217"></a>

## UE::IoStoreInsights::SActivityTableTreeView::SetRange

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.cpp, строка 87 · function

```
void UE::IoStoreInsights::SActivityTableTreeView::SetRange(double InStartTime,double InEndTime)
```

AST · строки 87–93

```
89 Записывает в bRangeDirty значение (StartTime != InStartTime) || (EndTime != InEndTime)
91 Записывает в StartTime значение InStartTime
92 Записывает в EndTime значение InEndTime
```

<a id="sym-423218"></a>

## UE::IoStoreInsights::SActivityTableTreeView::SetAnalysisSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.cpp, строка 97 · function

```
void UE::IoStoreInsights::SActivityTableTreeView::SetAnalysisSession(const TraceServices::IAnalysisSession * InAnalysisSession)
```

Выполняет присваивание AnalysisSession из InAnalysisSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в AnalysisSession значение InAnalysisSession
```

<a id="sym-423219"></a>

## UE::IoStoreInsights::SActivityTableTreeView::~SActivityTableTreeView

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 16 · prototype

```
UE::IoStoreInsights::SActivityTableTreeView::~SActivityTableTreeView()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423220"></a>

## UE::IoStoreInsights::SActivityTableTreeView::SLATE_BEGIN_ARGS

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 18 · function

```
UE::IoStoreInsights::SActivityTableTreeView::SLATE_BEGIN_ARGS(SActivityTableTreeView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-423221"></a>

## UE::IoStoreInsights::SActivityTableTreeView::SLATE_END_ARGS

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 19 · prototype

```
UE::IoStoreInsights::SActivityTableTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-423222"></a>

## UE::IoStoreInsights::SActivityTableTreeView::GetActivityTable

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 23 · function

```
TSharedPtr<FIoStoreActivityTable> UE::IoStoreInsights::SActivityTableTreeView::GetActivityTable()
```

AST · строки 23–23

```
23 Возвращает StaticCastSharedPtr<FIoStoreActivityTable>(GetTable())
```

<a id="sym-423223"></a>

## UE::IoStoreInsights::SActivityTableTreeView::GetActivityTable

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 24 · function

```
const TSharedPtr<FIoStoreActivityTable> UE::IoStoreInsights::SActivityTableTreeView::GetActivityTable() const
```

AST · строки 24–24

```
24 Возвращает StaticCastSharedPtr<FIoStoreActivityTable>(GetTable())
```

<a id="sym-423224"></a>

## UE::IoStoreInsights::SActivityTableTreeView::SetRange

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 26 · prototype

```
void UE::IoStoreInsights::SActivityTableTreeView::SetRange(double InStartTime,double InEndTime)
```

[Разбор связанной реализации](symbols-0424.md#sym-423217)

<a id="sym-423225"></a>

## UE::IoStoreInsights::SActivityTableTreeView::SetAnalysisSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 27 · prototype

```
void UE::IoStoreInsights::SActivityTableTreeView::SetAnalysisSession(const TraceServices::IAnalysisSession * InAnalysisSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423218)

<a id="sym-423226"></a>

## UE::IoStoreInsights::SActivityTableTreeView::Tick

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 29 · prototype

```
void UE::IoStoreInsights::SActivityTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0424.md#sym-423213)

<a id="sym-423227"></a>

## UE::IoStoreInsights::SActivityTableTreeView::RebuildTree

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreActivityTableTreeView.h, строка 30 · prototype

```
void UE::IoStoreInsights::SActivityTableTreeView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0424.md#sym-423214)

<a id="sym-423228"></a>

## UE::IoStoreInsights::Private::SReadSizeHistogramViewRow::SLATE_BEGIN_ARGS

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.cpp, строка 22 · function

```
UE::IoStoreInsights::Private::SReadSizeHistogramViewRow::SLATE_BEGIN_ARGS(SReadSizeHistogramViewRow)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-423229"></a>

## UE::IoStoreInsights::Private::SReadSizeHistogramViewRow::SLATE_END_ARGS

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.cpp, строка 23 · function

```
UE::IoStoreInsights::Private::SReadSizeHistogramViewRow::SLATE_END_ARGS()
```

Границы Ctags · строки 23–29

```
27 Записывает в Item значение InItem
28 Вызывает SMultiColumnTableRow<TSharedPtr<Private::FReadSizeHistogramItem>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-423230"></a>

## UE::IoStoreInsights::Private::SReadSizeHistogramViewRow::GenerateWidgetForColumn

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.cpp, строка 31 · function

```
TSharedRef<SWidget> UE::IoStoreInsights::Private::SReadSizeHistogramViewRow::GenerateWidgetForColumn(const FName & Column)
```

AST · строки 31–81

```
33 Если (Column == Private::ColumnQuantizedReadSize)
35   Возвращает SNew(STextBlock) .Text(FText::AsMemory(Item->QuantizedReadSize))
38 Если (Column == Private::ColumnQuantizedReadCountGraph)
40   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.1f) [ SNew(STextBlock) .Text(FText::AsPercent(Item->CountAsPct)) .TextStyle(FAppStyle::Get(), "TreeTable.Tooltip") ] +SHorizontalBox::Slot() .FillWidth(0.9f) [ SNew(SProgressBar) .Percent(Item->CountAsPctNormalized) .BorderPadding(FVector2D(4, 4)) .BarFillStyle(EProgressBarFillStyle::Scale) .BackgroundImage(FAppStyle::Get().GetBrush("NoBrush")) .FillImage(FAppStyle::Get().GetBrush("WhiteBrush")) ]
60 Иначе
60   Если (Column == Private::ColumnQuantizedReadCount)
62     Возвращает SNew(STextBlock) .Text(FText::AsNumber(Item->Count))
65   Иначе
65     Если (Column == Private::ColumnQuantizedReadTime)
67       Если (Item->Count > 0)
69         Объявляет — const double AvgDuration = (Item->MinDuration + Item->MaxDuration) / 2.0;
70         Возвращает SNew(STextBlock) .Text(FText::FromString(*UE::Insights::FormatTimeAuto(AvgDuration)))
73       Иначе
75         Возвращает SNew(STextBlock) .Text(LOCTEXT("NotApplicable","N/A"))
80 Возвращает SNullWidget::NullWidget
```

<a id="sym-423231"></a>

## UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::Construct

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.cpp, строка 91 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::Construct(const FArguments & InArgs)
```

AST · строки 91–119

```
93 Вызывает Super::Construct( Super::FArguments() .ListItemsSource(InArgs._ListItemsSource) .ScrollbarVisibility(EVisibility::Visible) .OnGenerateRow(this, &SIoStoreAnalysisReadSizeHistogramView::OnGenerateRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(Private::ColumnQuantizedReadSize) .DefaultLabel(LOCTEXT("ColumnQuantizedReadSize", "Quantized Size")) .FillWidth(0.20f) +SHeaderRow::Column(Private::ColumnQuantizedReadCountGraph) .DefaultLabel(LOCTEXT("ColumnQuantizedReadGraph", "Histogram")) .FillWidth(0.45f) +SHeaderRow::Column(Private::ColumnQuantizedReadCount) .DefaultLabel(LOCTEXT("ColumnQuantizedReadCount", "Num. Reads")) .FillWidth(0.15f) +SHeaderRow::Column(Private::ColumnQuantizedReadTime) .DefaultLabel(LOCTEXT("ColumnQuantizedReadTime", "Avg. Duration")) .FillWidth(0.20f) ) )
```

<a id="sym-423232"></a>

## UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::OnGenerateRow

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.cpp, строка 122 · function

```
TSharedRef<ITableRow> UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::OnGenerateRow(TSharedPtr<Private::FReadSizeHistogramItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами Private::SReadSizeHistogramViewRow, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает SNew(Private::SReadSizeHistogramViewRow, OwnerTable, Item)
```

<a id="sym-423233"></a>

## UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::SetAnalysisSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.cpp, строка 129 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::SetAnalysisSession(const TraceServices::IAnalysisSession * InAnalysisSession)
```

Выполняет присваивание AnalysisSession из InAnalysisSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в AnalysisSession значение InAnalysisSession
```

<a id="sym-423234"></a>

## UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::SLATE_BEGIN_ARGS

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.h, строка 32 · function

```
UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::SLATE_BEGIN_ARGS(SIoStoreAnalysisReadSizeHistogramView)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-423235"></a>

## UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::SLATE_ARGUMENT

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.h, строка 33 · prototype

```
UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::SLATE_ARGUMENT(TArray<TSharedPtr<Private::FReadSizeHistogramItem>> *,ListItemsSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-423236"></a>

## UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::Construct

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.h, строка 37 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0424.md#sym-423231)

<a id="sym-423237"></a>

## UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::SetAnalysisSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.h, строка 38 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::SetAnalysisSession(const TraceServices::IAnalysisSession * InAnalysisSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423233)

<a id="sym-423238"></a>

## UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::OnGenerateRow

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisReadSizeHistogramView.h, строка 43 · prototype

```
TSharedRef<ITableRow> UE::IoStoreInsights::SIoStoreAnalysisReadSizeHistogramView::OnGenerateRow(TSharedPtr<Private::FReadSizeHistogramItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0424.md#sym-423232)

<a id="sym-423239"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::Construct

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 21 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::Construct(const FArguments & InArgs)
```

AST · строки 21–86

```
24 Объявляет — TSharedPtr<SHorizontalBox> ViewModeSelectorsBox;
25 Объявляет — TSharedPtr<SWidgetSwitcher> ViewModeSwitcher;
26 Операция — ChildSlot [ SNew(SVerticalBox) // view mode selection +SVerticalBox::Slot() .AutoHeight() .Padding(8,2) [ SAssignNew(ViewModeSelectorsBox, SHorizontalBox) ] // active view mode panel +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(3) [ SAssignNew(ViewModeSwitcher, SWidgetSwitcher) .WidgetIndex(this, &SIoStoreAnalysisTab::GetSelectedViewModeIndex) ] ]
49 Объявляет — auto AddViewMode = [this, &ViewModeSelectorsBox, &ViewModeSwitcher]( EViewMode InViewMode, const FText& InText) { // add mode selection button ViewModeSelectorsBox->AddSlot() .AutoWidth() .Padding(4) [ SNew(SCheckBox) .Style(&FAppStyle::GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked( this, &SIoStoreAnalysisTab::IsViewModeSelected, InViewMode ) .OnCheckStateChanged( this, &SIoStoreAnalysisTab::OnViewModeCheckStateChange, InViewMode ) [ SNew(STextBlock) .Text(InText) ] ]; // return a new slot for the mode's panel return ViewModeSwitcher->AddSlot(); };
71 Объявляет — TSharedRef<FIoStoreActivityTable> ActivityTable = MakeShared<FIoStoreActivityTable>();
72 Вызывает ActivityTable->Reset()
73 Операция — AddViewMode(EViewMode::ReadActivity, LOCTEXT("ViewMode_ReadActivity", "Read Activity")) [ SAssignNew(ActivityTableTreeView, SActivityTableTreeView, ActivityTable ) ]
78 Операция — AddViewMode(EViewMode::ReadSizes, LOCTEXT("ViewMode_ReadSizes", "Read Size Histogram")) [ SAssignNew(ReadSizeHistogramView, SIoStoreAnalysisReadSizeHistogramView) .ListItemsSource(&ReadSizeHistogramItems) ]
85 Вызывает RefreshNodes()
```

<a id="sym-423240"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::Construct::__anon96056cc40102

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 50 · function

```
UE::IoStoreInsights::SIoStoreAnalysisTab::Construct::__anon96056cc40102( EViewMode InViewMode, const FText& InText)
```

Лямбда AST · строки 50–68

```
49 Захват лямбды — [this, &ViewModeSelectorsBox, &ViewModeSwitcher]
52 Операция — ViewModeSelectorsBox->AddSlot() .AutoWidth() .Padding(4) [ SNew(SCheckBox) .Style(&FAppStyle::GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked( this, &SIoStoreAnalysisTab::IsViewModeSelected, InViewMode ) .OnCheckStateChanged( this, &SIoStoreAnalysisTab::OnViewModeCheckStateChange, InViewMode ) [ SNew(STextBlock) .Text(InText) ] ]
67 Возвращает ViewModeSwitcher->AddSlot()
```

<a id="sym-423241"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::~SIoStoreAnalysisTab

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 90 · function

```
UE::IoStoreInsights::SIoStoreAnalysisTab::~SIoStoreAnalysisTab()
```

AST · строки 90–97

```
92 Если (TimingViewSession)
94   Вызывает TimingViewSession->OnTimeMarkerChanged().RemoveAll(this)
95   Вызывает TimingViewSession->OnSelectionChanged().RemoveAll(this)
```

<a id="sym-423242"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::SetSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 101 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::SetSession(UE::Insights::Timing::ITimingViewSession * InTimingViewSession,const TraceServices::IAnalysisSession * InAnalysisSession,const FIoStoreInsightsViewSharedState * InSharedStatePtr)
```

AST · строки 101–129

```
103 Если (TimingViewSession == InTimingViewSession)
105   Завершает вызов без значения
108 Если (TimingViewSession)
110   Вызывает TimingViewSession->OnTimeMarkerChanged().RemoveAll(this)
111   Вызывает TimingViewSession->OnSelectionChanged().RemoveAll(this)
112   Вызывает TimingViewSession->OnSelectedEventChanged().RemoveAll(this)
115 Записывает в TimingViewSession значение InTimingViewSession
116 Записывает в AnalysisSession значение InAnalysisSession
117 Записывает в SharedStatePtr значение InSharedStatePtr
118 Вызывает ReadSizeHistogramView->SetAnalysisSession(AnalysisSession)
119 Вызывает ActivityTableTreeView->SetAnalysisSession(AnalysisSession)
121 Если (InTimingViewSession)
123   Вызывает InTimingViewSession->OnTimeMarkerChanged().AddSP(this, &SIoStoreAnalysisTab::HandleTimeMarkerChanged)
124   Вызывает InTimingViewSession->OnSelectionChanged().AddSP(this, &SIoStoreAnalysisTab::HandleSelectionChanged)
125   Вызывает TimingViewSession->OnSelectedEventChanged().AddSP(this, &SIoStoreAnalysisTab::HandleSelectionEventChanged)
128 Вызывает RefreshNodes()
```

<a id="sym-423243"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::IsSessionSet

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 133 · function

```
bool UE::IoStoreInsights::SIoStoreAnalysisTab::IsSessionSet() const
```

Результат определяет оператор != для левого операнда TimingViewSession и правого операнда nullptr.

AST · строки 133–136

```
135 Возвращает TimingViewSession != nullptr
```

<a id="sym-423244"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::HandleTimeMarkerChanged

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 140 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

AST · строки 140–149

```
142 Если (!FMath::IsNearlyEqual(StartTime, InTimeMarker) && !FMath::IsNearlyEqual(EndTime, InTimeMarker))
144   Записывает в StartTime значение InTimeMarker
145   Записывает в EndTime значение InTimeMarker
147   Вызывает RefreshNodes()
```

<a id="sym-423245"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::HandleSelectionChanged

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 153 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::HandleSelectionChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

AST · строки 153–162

```
155 Если (InFlags != UE::Insights::Timing::ETimeChangedFlags::Interactive)
157   Записывает в StartTime значение InStartTime
158   Записывает в EndTime значение InEndTime
160   Вызывает RefreshNodes()
```

<a id="sym-423246"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::HandleSelectionEventChanged

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 166 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::HandleSelectionEventChanged(const TSharedPtr<const ITimingEvent> InEvent)
```

AST · строки 166–179

```
168 Если (InEvent)
170   Объявляет — const double EventStartTime = InEvent->GetStartTime();
171   Объявляет — const double EventEndTime = InEvent->GetEndTime();
172   Если (!FMath::IsNearlyEqual(StartTime, EventStartTime) && !FMath::IsNearlyEqual(EndTime, EventEndTime))
174     Записывает в StartTime значение EventStartTime
175     Записывает в EndTime значение EventEndTime
176     Вызывает RefreshNodes()
```

<a id="sym-423247"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::GetSelectedViewModeIndex

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 183 · function

```
int32 UE::IoStoreInsights::SIoStoreAnalysisTab::GetSelectedViewModeIndex() const
```

AST · строки 183–186

```
185 Возвращает (int32)ViewMode
```

<a id="sym-423248"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::IsViewModeSelected

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 190 · function

```
ECheckBoxState UE::IoStoreInsights::SIoStoreAnalysisTab::IsViewModeSelected(EViewMode Mode) const
```

AST · строки 190–193

```
192 Возвращает (Mode == ViewMode) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-423249"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::OnViewModeCheckStateChange

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 197 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::OnViewModeCheckStateChange(ECheckBoxState State,EViewMode Mode)
```

AST · строки 197–203

```
199 Если (State == ECheckBoxState::Checked)
201   Записывает в ViewMode значение Mode
```

<a id="sym-423250"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 207 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes()
```

AST · строки 207–229

```
209 Если (TimingViewSession && AnalysisSession && SharedStatePtr)
211   Если (EndTime < 0)
213     Записывает в EndTime значение +std::numeric_limits<double>::infinity()
216   Если (StartTime <= EndTime && EndTime >= 0.0)
218     Объявляет — const FIoStoreInsightsProvider* Provider = AnalysisSession->ReadProvider<FIoStoreInsightsProvider>(IIoStoreInsightsProvider::ProviderName);
219     Если (Provider)
221       Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
222       Вызывает RefreshNodes_IoStoreActivity(Provider)
227 Вызывает ReadSizeHistogramView->RebuildList()
228 Вызывает ActivityTableTreeView->SetRange(StartTime, EndTime)
```

<a id="sym-423251"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 233 · function

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity(const FIoStoreInsightsProvider * Provider)
```

AST · строки 233–314

```
235 Объявляет — const IIoStoreInsightsProvider* IoStoreActivityProvider = AnalysisSession ? AnalysisSession->ReadProvider<IIoStoreInsightsProvider>(FIoStoreInsightsProvider::ProviderName) : nullptr;
237 Объявляет — uint32 TotalReads = 0;
239 Объявляет — uint64 MinQuantizedReadSize = std::numeric_limits<uint64>::max();
240 Объявляет — uint64 MaxQuantizedReadSize = 0;
241 Объявляет — TMap<uint64,TSharedPtr<Private::FReadSizeHistogramItem>> QuantizedSizeToHisogramItemMap;
242 Вызывает ReadSizeHistogramItems.Reset()
244 Вызывает Provider->EnumerateIoStoreRequests([this, &TotalReads, &MinQuantizedReadSize, &MaxQuantizedReadSize, &QuantizedSizeToHisogramItemMap](const FIoStoreRequest& IoStoreRequest, const IIoStoreInsightsProvider::Timeline& Timeline) { Timeline.EnumerateEvents(StartTime, EndTime, [this, &TotalReads, &MinQuantizedReadSize, &MaxQuantizedReadSize, &QuantizedSizeToHisogramItemMap](double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity) { if (IoStoreActivity->ActivityType == EIoStoreActivityType::Request_Read && IoStoreActivity->EndTime > 0 && !IoStoreActivity->Failed) { // build the table of quantized reads uint64 QuantizedReadSize = FPlatformMath::RoundUpToPowerOfTwo64(IoStoreActivity->ActualSize); MaxQuantizedReadSize = FMath::Max(MaxQuantizedReadSize, QuantizedReadSize); MinQuantizedReadSize = FMath::Min(MinQuantizedReadSize, QuantizedReadSize); double Duration = (IoStoreActivity->EndTime - IoStoreActivity->StartTime); TSharedPtr<Private::FReadSizeHistogramItem> HistogramItem; if (!QuantizedSizeToHisogramItemMap.Contains(QuantizedReadSize)) { HistogramItem = MakeShared<Private::FReadSizeHistogramItem>(); HistogramItem->QuantizedReadSize = QuantizedReadSize; HistogramItem->MinDuration = Duration; HistogramItem->MaxDuration = Duration; QuantizedSizeToHisogramItemMap.Add(QuantizedReadSize, HistogramItem); ReadSizeHistogramItems.Add(HistogramItem); } else { HistogramItem = QuantizedSizeToHisogramItemMap.FindRef(QuantizedReadSize); } TotalReads++; HistogramItem->Count++; HistogramItem->MinDuration = FMath::Min(Duration, HistogramItem->MinDuration); HistogramItem->MaxDuration = FMath::Max(Duration, HistogramItem->MaxDuration); } return TraceServices::EEventEnumerate::Continue; }); return true; })
286 Цикл — for (uint64 MissingQuantizedReadSize = MinQuantizedReadSize; MissingQuantizedReadSize < MaxQuantizedReadSize || MissingQuantizedReadSize == 0; MissingQuantizedReadSize <<= 1)
288   Если (!QuantizedSizeToHisogramItemMap.Contains(MissingQuantizedReadSize))
290     Объявляет — TSharedPtr<Private::FReadSizeHistogramItem> HistogramItem = MakeShared<Private::FReadSizeHistogramItem>();
291     Записывает в HistogramItem->QuantizedReadSize значение MissingQuantizedReadSize
292     Вызывает QuantizedSizeToHisogramItemMap.Add(MissingQuantizedReadSize, HistogramItem)
293     Вызывает ReadSizeHistogramItems.Add(HistogramItem)
298 Вызывает ReadSizeHistogramItems.Sort( []( const TSharedPtr<Private::FReadSizeHistogramItem>& A, const TSharedPtr<Private::FReadSizeHistogramItem>& B) { return A->QuantizedReadSize < B->QuantizedReadSize; })
304 Объявляет — float MaxPct = 0.0f;
305 Перебор — for (const TSharedPtr<Private::FReadSizeHistogramItem>& HistogramItem : ReadSizeHistogramItems)
307   Записывает в HistogramItem->CountAsPct значение (float)HistogramItem->Count / (float)TotalReads
308   Записывает в MaxPct значение FMath::Max(MaxPct, HistogramItem->CountAsPct)
310 Перебор — for (const TSharedPtr<Private::FReadSizeHistogramItem>& HistogramItem : ReadSizeHistogramItems)
312   Записывает в HistogramItem->CountAsPctNormalized значение HistogramItem->CountAsPct * (1.0f / MaxPct)
```

<a id="sym-423252"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity::__anon96056cc40202

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 245 · function

```
UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity::__anon96056cc40202(const FIoStoreRequest& IoStoreRequest, const IIoStoreInsightsProvider::Timeline& Timeline)
```

Лямбда AST · строки 245–282

```
244 Захват лямбды — [this, &TotalReads, &MinQuantizedReadSize, &MaxQuantizedReadSize, &QuantizedSizeToHisogramItemMap]
246 Вызывает Timeline.EnumerateEvents(StartTime, EndTime, [this, &TotalReads, &MinQuantizedReadSize, &MaxQuantizedReadSize, &QuantizedSizeToHisogramItemMap](double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity) { if (IoStoreActivity->ActivityType == EIoStoreActivityType::Request_Read && IoStoreActivity->EndTime > 0 && !IoStoreActivity->Failed) { // build the table of quantized reads uint64 QuantizedReadSize = FPlatformMath::RoundUpToPowerOfTwo64(IoStoreActivity->ActualSize); MaxQuantizedReadSize = FMath::Max(MaxQuantizedReadSize, QuantizedReadSize); MinQuantizedReadSize = FMath::Min(MinQuantizedReadSize, QuantizedReadSize); double Duration = (IoStoreActivity->EndTime - IoStoreActivity->StartTime); TSharedPtr<Private::FReadSizeHistogramItem> HistogramItem; if (!QuantizedSizeToHisogramItemMap.Contains(QuantizedReadSize)) { HistogramItem = MakeShared<Private::FReadSizeHistogramItem>(); HistogramItem->QuantizedReadSize = QuantizedReadSize; HistogramItem->MinDuration = Duration; HistogramItem->MaxDuration = Duration; QuantizedSizeToHisogramItemMap.Add(QuantizedReadSize, HistogramItem); ReadSizeHistogramItems.Add(HistogramItem); } else { HistogramItem = QuantizedSizeToHisogramItemMap.FindRef(QuantizedReadSize); } TotalReads++; HistogramItem->Count++; HistogramItem->MinDuration = FMath::Min(Duration, HistogramItem->MinDuration); HistogramItem->MaxDuration = FMath::Max(Duration, HistogramItem->MaxDuration); } return TraceServices::EEventEnumerate::Continue; })
281 Возвращает true
```

<a id="sym-423253"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity::__anon96056cc40202::__anon96056cc40302

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 247 · function

```
UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity::__anon96056cc40202::__anon96056cc40302(double EventStartTime, double EventEndTime, uint32 EventDepth, const FIoStoreActivity* IoStoreActivity)
```

Лямбда AST · строки 247–279

```
246 Захват лямбды — [this, &TotalReads, &MinQuantizedReadSize, &MaxQuantizedReadSize, &QuantizedSizeToHisogramItemMap]
248 Если (IoStoreActivity->ActivityType == EIoStoreActivityType::Request_Read && IoStoreActivity->EndTime > 0 && !IoStoreActivity->Failed)
251   Объявляет — uint64 QuantizedReadSize = FPlatformMath::RoundUpToPowerOfTwo64(IoStoreActivity->ActualSize);
252   Записывает в MaxQuantizedReadSize значение FMath::Max(MaxQuantizedReadSize, QuantizedReadSize)
253   Записывает в MinQuantizedReadSize значение FMath::Min(MinQuantizedReadSize, QuantizedReadSize)
255   Объявляет — double Duration = (IoStoreActivity->EndTime - IoStoreActivity->StartTime);
257   Объявляет — TSharedPtr<Private::FReadSizeHistogramItem> HistogramItem;
258   Если (!QuantizedSizeToHisogramItemMap.Contains(QuantizedReadSize))
260     Записывает в HistogramItem значение MakeShared<Private::FReadSizeHistogramItem>()
261     Записывает в HistogramItem->QuantizedReadSize значение QuantizedReadSize
262     Записывает в HistogramItem->MinDuration значение Duration
263     Записывает в HistogramItem->MaxDuration значение Duration
264     Вызывает QuantizedSizeToHisogramItemMap.Add(QuantizedReadSize, HistogramItem)
265     Вызывает ReadSizeHistogramItems.Add(HistogramItem)
267   Иначе
269     Записывает в HistogramItem значение QuantizedSizeToHisogramItemMap.FindRef(QuantizedReadSize)
272   Операция — TotalReads++
273   Операция — HistogramItem->Count++
274   Записывает в HistogramItem->MinDuration значение FMath::Min(Duration, HistogramItem->MinDuration)
275   Записывает в HistogramItem->MaxDuration значение FMath::Max(Duration, HistogramItem->MaxDuration)
278 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-423254"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity::__anon96056cc40402

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.cpp, строка 299 · function

```
UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity::__anon96056cc40402( const TSharedPtr<Private::FReadSizeHistogramItem>& A, const TSharedPtr<Private::FReadSizeHistogramItem>& B)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — []
300 Возвращает A->QuantizedReadSize < B->QuantizedReadSize
```

<a id="sym-423255"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::SLATE_BEGIN_ARGS

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 32 · function

```
UE::IoStoreInsights::SIoStoreAnalysisTab::SLATE_BEGIN_ARGS(SIoStoreAnalysisTab)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-423256"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::~SIoStoreAnalysisTab

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 34 · prototype

```
SLATE_END_ARGS () UE::IoStoreInsights::SIoStoreAnalysisTab::~SIoStoreAnalysisTab()
```

Реализация для этой записи пока не установлена.

<a id="sym-423257"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::Construct

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 36 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0424.md#sym-423239)

<a id="sym-423258"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::SetSession

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 38 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::SetSession(UE::Insights::Timing::ITimingViewSession * InTimingViewSession,const TraceServices::IAnalysisSession * InAnalysisSession,const FIoStoreInsightsViewSharedState * InSharedStatePtr)
```

[Разбор связанной реализации](symbols-0424.md#sym-423242)

<a id="sym-423259"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::IsSessionSet

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 39 · prototype

```
bool UE::IoStoreInsights::SIoStoreAnalysisTab::IsSessionSet() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423243)

<a id="sym-423260"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::HandleTimeMarkerChanged

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 48 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

[Разбор связанной реализации](symbols-0424.md#sym-423244)

<a id="sym-423261"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::HandleSelectionChanged

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 49 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::HandleSelectionChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0424.md#sym-423245)

<a id="sym-423262"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::HandleSelectionEventChanged

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 50 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::HandleSelectionEventChanged(const TSharedPtr<const ITimingEvent> InEvent)
```

[Разбор связанной реализации](symbols-0424.md#sym-423246)

<a id="sym-423263"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::GetSelectedViewModeIndex

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 52 · prototype

```
int32 UE::IoStoreInsights::SIoStoreAnalysisTab::GetSelectedViewModeIndex() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423247)

<a id="sym-423264"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::IsViewModeSelected

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 53 · prototype

```
ECheckBoxState UE::IoStoreInsights::SIoStoreAnalysisTab::IsViewModeSelected(EViewMode Mode) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423248)

<a id="sym-423265"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::OnViewModeCheckStateChange

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 54 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::OnViewModeCheckStateChange(ECheckBoxState State,EViewMode Mode)
```

[Разбор связанной реализации](symbols-0424.md#sym-423249)

<a id="sym-423266"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 56 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes()
```

[Разбор связанной реализации](symbols-0424.md#sym-423250)

<a id="sym-423267"></a>

## UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity

Plugins/IoStoreInsights/Source/IoStoreInsights/Private/Widgets/SIoStoreAnalysisTab.h, строка 57 · prototype

```
void UE::IoStoreInsights::SIoStoreAnalysisTab::RefreshNodes_IoStoreActivity(const FIoStoreInsightsProvider * Provider)
```

[Разбор связанной реализации](symbols-0424.md#sym-423251)

<a id="sym-423268"></a>

## UE::IoStoreInsights::IIoStoreInsightsProvider::~IIoStoreInsightsProvider

Plugins/IoStoreInsights/Source/IoStoreInsights/Public/IIoStoreInsightsProvider.h, строка 52 · prototype

```
UE::IoStoreInsights::IIoStoreInsightsProvider::~IIoStoreInsightsProvider()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423269"></a>

## UE::IoStoreInsights::IIoStoreInsightsProvider::EnumerateIoStoreRequests

Plugins/IoStoreInsights/Source/IoStoreInsights/Public/IIoStoreInsightsProvider.h, строка 53 · prototype

```
void UE::IoStoreInsights::IIoStoreInsightsProvider::EnumerateIoStoreRequests(TFunctionRef<bool (const FIoStoreRequest &,const Timeline &)> Callback) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-423270"></a>

## UE::IoStoreInsights::IIoStoreInsightsProvider::GetIoStoreRequest

Plugins/IoStoreInsights/Source/IoStoreInsights/Public/IIoStoreInsightsProvider.h, строка 55 · prototype

```
const FIoStoreRequest & UE::IoStoreInsights::IIoStoreInsightsProvider::GetIoStoreRequest(uint32 IoStoreRequestIndex) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-423271"></a>

## UE::IoStoreInsights::ReadIoStoreInsightsProvider

Plugins/IoStoreInsights/Source/IoStoreInsights/Public/IIoStoreInsightsProvider.h, строка 58 · prototype

```
const IIoStoreInsightsProvider * UE::IoStoreInsights::ReadIoStoreInsightsProvider(const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0424.md#sym-423124)

<a id="sym-423272"></a>

## UE::IoStoreInsights::LexToString

Plugins/IoStoreInsights/Source/IoStoreInsights/Public/IIoStoreInsightsProvider.h, строка 60 · prototype

```
const TCHAR * UE::IoStoreInsights::LexToString(EIoStoreActivityType ActivityType)
```

[Разбор связанной реализации](symbols-0424.md#sym-423125)

<a id="sym-423273"></a>

## DEFINE_LOG_CATEGORY

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/JsonBlueprintGraphLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogJsonBlueprintGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-423274"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/JsonBlueprintGraphLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogJsonBlueprintGraph,VeryVerbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-423275"></a>

## UK2Node_GetJsonField::UK2Node_GetJsonField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 12 · function

```
UK2Node_GetJsonField::UK2Node_GetJsonField()
```

AST · строки 12–15

```
14 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UJsonBlueprintFunctionLibrary, GetField), UJsonBlueprintFunctionLibrary::StaticClass())
```

<a id="sym-423276"></a>

## UK2Node_GetJsonField::AllocateDefaultPins

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 17 · function

```
void UK2Node_GetJsonField::AllocateDefaultPins()
```

AST · строки 17–62

```
19 Вызывает Super::AllocateDefaultPins()
22 Операция — struct FPinStatics { int32 InputJsonObjectPinIndex = -1; int32 InputFieldNamePinIndex = -1; int32 InputArrayIndexPinIndex = -1; int32 OutputValuePinIndex = -1; int32 OutputResultPinIndex = -1; FPinStatics(const TArray<UEdGraphPin*>& InPins) { // Pins as per UJsonBlueprintFunctionLibrary::GetField(...) InputJsonObjectPinIndex = FindPinByName(InPins, TEXT("self")); // default name, won't change
			InputFieldNamePinIndex = FindPinByName(InPins, TEXT("FieldName"));

			OutputValuePinIndex = FindPinByName(InPins, TEXT("OutValue"));
			OutputResultPinIndex = FindPinByName(InPins, TEXT("ReturnValue"));	// default name, won't change } static int32 FindPinByName(const TArray<UEdGraphPin*>& InPins, const FName& InName) { return InPins.IndexOfByPredicate([&InName](const UEdGraphPin* InPin) { return InPin->GetFName() == InName; }); } }
49 Объявляет — static FPinStatics PinInfo(Pins);
51 Объявляет — UEdGraphPin* InputJsonObjectPin = GetPinAt(PinInfo.InputJsonObjectPinIndex);
52 Вызывает check(InputJsonObjectPin)
54 Объявляет — UEdGraphPin* InputFieldNamePin = GetPinAt(PinInfo.InputFieldNamePinIndex);
55 Вызывает check(InputFieldNamePin)
57 Объявляет — UEdGraphPin* OutputValuePin = GetPinAt(PinInfo.OutputValuePinIndex);
58 Вызывает check(OutputValuePin)
60 Объявляет — UEdGraphPin* OutputResultPin = GetPinAt(PinInfo.OutputResultPinIndex);
61 Вызывает check(OutputResultPin)
```

<a id="sym-423277"></a>

## UK2Node_GetJsonField::AllocateDefaultPins::FPinStatics::FPinStatics

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 31 · function

```
UK2Node_GetJsonField::AllocateDefaultPins::FPinStatics::FPinStatics(const TArray<UEdGraphPin * > & InPins)
```

AST · строки 31–39

```
34 Записывает в InputJsonObjectPinIndex значение FindPinByName(InPins, TEXT("self"))
35 Записывает в InputFieldNamePinIndex значение FindPinByName(InPins, TEXT("FieldName"))
37 Записывает в OutputValuePinIndex значение FindPinByName(InPins, TEXT("OutValue"))
38 Записывает в OutputResultPinIndex значение FindPinByName(InPins, TEXT("ReturnValue"))
```

<a id="sym-423278"></a>

## UK2Node_GetJsonField::AllocateDefaultPins::FPinStatics::FindPinByName

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 41 · function

```
int32 UK2Node_GetJsonField::AllocateDefaultPins::FPinStatics::FindPinByName(const TArray<UEdGraphPin * > & InPins,const FName & InName)
```

AST · строки 41–47

```
43 Возвращает InPins.IndexOfByPredicate([&InName](const UEdGraphPin* InPin) { return InPin->GetFName() == InName; })
```

<a id="sym-423279"></a>

## UK2Node_GetJsonField::AllocateDefaultPins::FPinStatics::FindPinByName::__anon946e6b5b0102

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 44 · function

```
UK2Node_GetJsonField::AllocateDefaultPins::FPinStatics::FindPinByName::__anon946e6b5b0102(const UEdGraphPin* InPin)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&InName]
45 Возвращает InPin->GetFName() == InName
```

<a id="sym-423280"></a>

## UK2Node_GetJsonField::GetTooltipText

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 64 · function

```
FText UK2Node_GetJsonField::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TooltipText", "Get the specified Json Field, the type is determined by the output target property.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LOCTEXT("TooltipText", "Get the specified Json Field, the type is determined by the output target property.")
```

<a id="sym-423281"></a>

## UK2Node_GetJsonField::IsNodePure

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 69 · function

```
bool UK2Node_GetJsonField::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-423282"></a>

## UK2Node_GetJsonField::GetMenuActions

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 74 · function

```
void UK2Node_GetJsonField::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 74–84

```
76 Объявляет — const UClass* ActionKey = GetClass();
77 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
79   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
80   Вызывает check(NodeSpawner != nullptr)
82   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-423283"></a>

## UK2Node_GetJsonField::GetMenuCategory

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 86 · function

```
FText UK2Node_GetJsonField::GetMenuCategory() const
```

AST · строки 86–90

```
88 Объявляет — static FText MenuCategory = LOCTEXT("MenuCategory", "Json");
89 Возвращает MenuCategory
```

<a id="sym-423284"></a>

## UK2Node_GetJsonField::NotifyInputChanged

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.cpp, строка 92 · function

```
void UK2Node_GetJsonField::NotifyInputChanged() const
```

AST · строки 92–101

```
94 Если (UBlueprint* BP = GetBlueprint())
96   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
99 Объявляет — UEdGraph* Graph = GetGraph();
100 Вызывает Graph->NotifyNodeChanged(this)
```

<a id="sym-423285"></a>

## UK2Node_GetJsonField::UK2Node_GetJsonField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.h, строка 17 · prototype

```
UK2Node_GetJsonField::UK2Node_GetJsonField()
```

[Разбор связанной реализации](symbols-0424.md#sym-423275)

<a id="sym-423286"></a>

## UK2Node_GetJsonField::AllocateDefaultPins

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.h, строка 20 · prototype

```
void UK2Node_GetJsonField::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0424.md#sym-423276)

Комментарий исходника

```
//~ Begin UEdGraphNode Interface.
```

<a id="sym-423287"></a>

## UK2Node_GetJsonField::GetTooltipText

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.h, строка 21 · prototype

```
FText UK2Node_GetJsonField::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423280)

<a id="sym-423288"></a>

## UK2Node_GetJsonField::IsNodePure

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.h, строка 25 · prototype

```
bool UK2Node_GetJsonField::IsNodePure() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423281)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-423289"></a>

## UK2Node_GetJsonField::GetMenuActions

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.h, строка 26 · prototype

```
void UK2Node_GetJsonField::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423282)

<a id="sym-423290"></a>

## UK2Node_GetJsonField::GetMenuCategory

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.h, строка 27 · prototype

```
FText UK2Node_GetJsonField::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423283)

<a id="sym-423291"></a>

## UK2Node_GetJsonField::NotifyInputChanged

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_GetJsonField.h, строка 31 · prototype

```
void UK2Node_GetJsonField::NotifyInputChanged() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423284)

<a id="sym-423292"></a>

## UK2Node_SetJsonField::UK2Node_SetJsonField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 12 · function

```
UK2Node_SetJsonField::UK2Node_SetJsonField()
```

AST · строки 12–15

```
14 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UJsonBlueprintFunctionLibrary, SetField), UJsonBlueprintFunctionLibrary::StaticClass())
```

<a id="sym-423293"></a>

## UK2Node_SetJsonField::AllocateDefaultPins

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 17 · function

```
void UK2Node_SetJsonField::AllocateDefaultPins()
```

AST · строки 17–61

```
19 Вызывает Super::AllocateDefaultPins()
22 Операция — struct FPinStatics { int32 InputJsonObjectPinIndex = -1; int32 InputFieldNamePinIndex = -1; int32 InputValuePinIndex = -1; int32 OutputResultPinIndex = -1; FPinStatics(const TArray<UEdGraphPin*>& InPins) { // Pins as per UJsonBlueprintFunctionLibrary::SetField(...) InputJsonObjectPinIndex = FindPinByName(InPins, TEXT("self")); // default name, won't change
			InputFieldNamePinIndex = FindPinByName(InPins, TEXT("FieldName"));
			InputValuePinIndex = FindPinByName(InPins, TEXT("Value"));

			OutputResultPinIndex = FindPinByName(InPins, TEXT("ReturnValue"));	// default name, won't change } static int32 FindPinByName(const TArray<UEdGraphPin*>& InPins, const FName& InName) { return InPins.IndexOfByPredicate([&InName](const UEdGraphPin* InPin) { return InPin->GetFName() == InName; }); } }
48 Объявляет — static FPinStatics PinInfo(Pins);
50 Объявляет — UEdGraphPin* InputJsonObjectPin = GetPinAt(PinInfo.InputJsonObjectPinIndex);
51 Вызывает check(InputJsonObjectPin)
53 Объявляет — UEdGraphPin* InputFieldNamePin = GetPinAt(PinInfo.InputFieldNamePinIndex);
54 Вызывает check(InputFieldNamePin)
56 Объявляет — UEdGraphPin* InputValuePin = GetPinAt(PinInfo.InputValuePinIndex);
57 Вызывает check(InputValuePin)
59 Объявляет — UEdGraphPin* OutputResultPin = GetPinAt(PinInfo.OutputResultPinIndex);
60 Вызывает check(OutputResultPin)
```

<a id="sym-423294"></a>

## UK2Node_SetJsonField::AllocateDefaultPins::FPinStatics::FPinStatics

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 30 · function

```
UK2Node_SetJsonField::AllocateDefaultPins::FPinStatics::FPinStatics(const TArray<UEdGraphPin * > & InPins)
```

AST · строки 30–38

```
33 Записывает в InputJsonObjectPinIndex значение FindPinByName(InPins, TEXT("self"))
34 Записывает в InputFieldNamePinIndex значение FindPinByName(InPins, TEXT("FieldName"))
35 Записывает в InputValuePinIndex значение FindPinByName(InPins, TEXT("Value"))
37 Записывает в OutputResultPinIndex значение FindPinByName(InPins, TEXT("ReturnValue"))
```

<a id="sym-423295"></a>

## UK2Node_SetJsonField::AllocateDefaultPins::FPinStatics::FindPinByName

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 40 · function

```
int32 UK2Node_SetJsonField::AllocateDefaultPins::FPinStatics::FindPinByName(const TArray<UEdGraphPin * > & InPins,const FName & InName)
```

AST · строки 40–46

```
42 Возвращает InPins.IndexOfByPredicate([&InName](const UEdGraphPin* InPin) { return InPin->GetFName() == InName; })
```

<a id="sym-423296"></a>

## UK2Node_SetJsonField::AllocateDefaultPins::FPinStatics::FindPinByName::__anon26ec31e70102

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 43 · function

```
UK2Node_SetJsonField::AllocateDefaultPins::FPinStatics::FindPinByName::__anon26ec31e70102(const UEdGraphPin* InPin)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [&InName]
44 Возвращает InPin->GetFName() == InName
```

<a id="sym-423297"></a>

## UK2Node_SetJsonField::GetTooltipText

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 63 · function

```
FText UK2Node_SetJsonField::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TooltipText", "Set the specified Json Field, the type is determined by the input target property.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LOCTEXT("TooltipText", "Set the specified Json Field, the type is determined by the input target property.")
```

<a id="sym-423298"></a>

## UK2Node_SetJsonField::IsNodePure

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 68 · function

```
bool UK2Node_SetJsonField::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–71

```
70 Возвращает false
```

<a id="sym-423299"></a>

## UK2Node_SetJsonField::GetMenuActions

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 73 · function

```
void UK2Node_SetJsonField::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 73–83

```
75 Объявляет — const UClass* ActionKey = GetClass();
76 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
78   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
79   Вызывает check(NodeSpawner != nullptr)
81   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-423300"></a>

## UK2Node_SetJsonField::GetMenuCategory

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 85 · function

```
FText UK2Node_SetJsonField::GetMenuCategory() const
```

AST · строки 85–89

```
87 Объявляет — static FText MenuCategory = LOCTEXT("MenuCategory", "Json");
88 Возвращает MenuCategory
```

<a id="sym-423301"></a>

## UK2Node_SetJsonField::NotifyInputChanged

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.cpp, строка 91 · function

```
void UK2Node_SetJsonField::NotifyInputChanged() const
```

AST · строки 91–100

```
93 Если (UBlueprint* BP = GetBlueprint())
95   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
98 Объявляет — UEdGraph* Graph = GetGraph();
99 Вызывает Graph->NotifyNodeChanged(this)
```

<a id="sym-423302"></a>

## UK2Node_SetJsonField::UK2Node_SetJsonField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.h, строка 17 · prototype

```
UK2Node_SetJsonField::UK2Node_SetJsonField()
```

[Разбор связанной реализации](symbols-0424.md#sym-423292)

<a id="sym-423303"></a>

## UK2Node_SetJsonField::AllocateDefaultPins

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.h, строка 20 · prototype

```
void UK2Node_SetJsonField::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0424.md#sym-423293)

Комментарий исходника

```
//~ Begin UEdGraphNode Interface.
```

<a id="sym-423304"></a>

## UK2Node_SetJsonField::GetTooltipText

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.h, строка 21 · prototype

```
FText UK2Node_SetJsonField::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423297)

<a id="sym-423305"></a>

## UK2Node_SetJsonField::IsNodePure

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.h, строка 25 · prototype

```
bool UK2Node_SetJsonField::IsNodePure() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423298)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-423306"></a>

## UK2Node_SetJsonField::GetMenuActions

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.h, строка 26 · prototype

```
void UK2Node_SetJsonField::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423299)

<a id="sym-423307"></a>

## UK2Node_SetJsonField::GetMenuCategory

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.h, строка 27 · prototype

```
FText UK2Node_SetJsonField::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423300)

<a id="sym-423308"></a>

## UK2Node_SetJsonField::NotifyInputChanged

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_SetJsonField.h, строка 31 · prototype

```
void UK2Node_SetJsonField::NotifyInputChanged() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423301)

<a id="sym-423309"></a>

## UK2Node_StructToJsonString::UK2Node_StructToJsonString

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 13 · function

```
UK2Node_StructToJsonString::UK2Node_StructToJsonString()
```

AST · строки 13–18

```
15 Вызывает FunctionReference.SetExternalMember( GET_FUNCTION_NAME_CHECKED(UJsonBlueprintFunctionLibrary, StructToJsonString), UJsonBlueprintFunctionLibrary::StaticClass())
```

<a id="sym-423310"></a>

## UK2Node_StructToJsonString::AllocateDefaultPins

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 20 · function

```
void UK2Node_StructToJsonString::AllocateDefaultPins()
```

AST · строки 20–51

```
22 Вызывает Super::AllocateDefaultPins()
24 Объявляет — struct FPinStatics { int32 InputStructPinIndex = -1; int32 OutputStringIndex = -1; FPinStatics(const TArray<UEdGraphPin*>& InPins) { InputStructPinIndex = FindPinByName(InPins, TEXT("Struct")); OutputStringIndex = FindPinByName(InPins, TEXT("OutJsonString")); } static int32 FindPinByName(const TArray<UEdGraphPin*>& InPins, const FName& InName) { return InPins.IndexOfByPredicate([&InName](const UEdGraphPin* InPin)->bool { return InPin->GetFName() == InName; }); } } static PinInfo{Pins};
45 Объявляет — UEdGraphPin* InputStructPin = GetPinAt(PinInfo.InputStructPinIndex);
46 Вызывает check(InputStructPin)
48 Объявляет — UEdGraphPin* OutputStringPin = GetPinAt(PinInfo.OutputStringIndex);
49 Вызывает check(OutputStringPin)
```

<a id="sym-423311"></a>

## UK2Node_StructToJsonString::AllocateDefaultPins::FPinStatics::FPinStatics

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 29 · function

```
UK2Node_StructToJsonString::AllocateDefaultPins::FPinStatics::FPinStatics(const TArray<UEdGraphPin * > & InPins)
```

AST · строки 29–33

```
31 Записывает в InputStructPinIndex значение FindPinByName(InPins, TEXT("Struct"))
32 Записывает в OutputStringIndex значение FindPinByName(InPins, TEXT("OutJsonString"))
```

<a id="sym-423312"></a>

## UK2Node_StructToJsonString::AllocateDefaultPins::FPinStatics::FindPinByName

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 35 · function

```
int32 UK2Node_StructToJsonString::AllocateDefaultPins::FPinStatics::FindPinByName(const TArray<UEdGraphPin * > & InPins,const FName & InName)
```

AST · строки 35–41

```
37 Возвращает InPins.IndexOfByPredicate([&InName](const UEdGraphPin* InPin)->bool { return InPin->GetFName() == InName; })
```

<a id="sym-423313"></a>

## UK2Node_StructToJsonString::AllocateDefaultPins::FPinStatics::FindPinByName::__anoncfbcb4f60102

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 38 · function

```
bool UK2Node_StructToJsonString::AllocateDefaultPins::FPinStatics::FindPinByName::__anoncfbcb4f60102(const UEdGraphPin* InPin)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&InName]
39 Возвращает InPin->GetFName() == InName
```

<a id="sym-423314"></a>

## UK2Node_StructToJsonString::GetTooltipText

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 53 · function

```
FText UK2Node_StructToJsonString::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TooltipText", "Converts a Structure to a raw JSON string.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("TooltipText", "Converts a Structure to a raw JSON string.")
```

<a id="sym-423315"></a>

## UK2Node_StructToJsonString::IsNodePure

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 58 · function

```
bool UK2Node_StructToJsonString::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-423316"></a>

## UK2Node_StructToJsonString::GetMenuActions

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 63 · function

```
void UK2Node_StructToJsonString::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 63–73

```
65 Объявляет — const UClass* ActionKey = GetClass();
66 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
68   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
69   Вызывает check(NodeSpawner != nullptr)
71   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-423317"></a>

## UK2Node_StructToJsonString::GetMenuCategory

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 75 · function

```
FText UK2Node_StructToJsonString::GetMenuCategory() const
```

AST · строки 75–79

```
77 Объявляет — static FText MenuCategory = LOCTEXT("MenuCategory", "Json");
78 Возвращает MenuCategory
```

<a id="sym-423318"></a>

## UK2Node_StructToJsonString::NotifyInputChanged

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.cpp, строка 81 · function

```
void UK2Node_StructToJsonString::NotifyInputChanged() const
```

AST · строки 81–90

```
83 Если (UBlueprint* BP = GetBlueprint())
85   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
88 Объявляет — UEdGraph* Graph = GetGraph();
89 Вызывает Graph->NotifyNodeChanged(this)
```

<a id="sym-423319"></a>

## UK2Node_StructToJsonString::UK2Node_StructToJsonString

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.h, строка 15 · prototype

```
UK2Node_StructToJsonString::UK2Node_StructToJsonString()
```

[Разбор связанной реализации](symbols-0424.md#sym-423309)

<a id="sym-423320"></a>

## UK2Node_StructToJsonString::AllocateDefaultPins

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.h, строка 18 · prototype

```
void UK2Node_StructToJsonString::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0424.md#sym-423310)

Комментарий исходника

```
//~ Begin UEdGraphNode Interface.
```

<a id="sym-423321"></a>

## UK2Node_StructToJsonString::GetTooltipText

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.h, строка 19 · prototype

```
FText UK2Node_StructToJsonString::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423314)

<a id="sym-423322"></a>

## UK2Node_StructToJsonString::IsNodePure

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.h, строка 23 · prototype

```
bool UK2Node_StructToJsonString::IsNodePure() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423315)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-423323"></a>

## UK2Node_StructToJsonString::GetMenuActions

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.h, строка 24 · prototype

```
void UK2Node_StructToJsonString::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423316)

<a id="sym-423324"></a>

## UK2Node_StructToJsonString::GetMenuCategory

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.h, строка 25 · prototype

```
FText UK2Node_StructToJsonString::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423317)

<a id="sym-423325"></a>

## UK2Node_StructToJsonString::NotifyInputChanged

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintGraph/Private/K2Node_StructToJsonString.h, строка 29 · prototype

```
void UK2Node_StructToJsonString::NotifyInputChanged() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423318)

<a id="sym-423326"></a>

## UJsonBlueprintFunctionLibrary::FromString

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 13 · function

```
bool UJsonBlueprintFunctionLibrary::FromString(const FString & JsonString,FJsonObjectWrapper & OutJsonObject)
```

Возвращает результат OutJsonObject.JsonObjectFromString с аргументами JsonString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–18

```
17 Возвращает OutJsonObject.JsonObjectFromString(JsonString)
```

<a id="sym-423327"></a>

## UJsonBlueprintFunctionLibrary::FromFile

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 20 · function

```
bool UJsonBlueprintFunctionLibrary::FromFile(const FFilePath & File,FJsonObjectWrapper & OutJsonObject)
```

AST · строки 20–38

```
24 Если (!FPaths::FileExists(File.FilePath))
26   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("File not found: %s"), *File.FilePath), ELogVerbosity::Error)
27   Возвращает false
30 Объявляет — FString JsonString;
31 Если (!FFileHelper::LoadFileToString(JsonString, *File.FilePath))
33   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Error loading file: %s"), *File.FilePath), ELogVerbosity::Error)
34   Возвращает false
37 Возвращает FromString(JsonString, OutJsonObject)
```

<a id="sym-423328"></a>

## UJsonBlueprintFunctionLibrary::ToString

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 40 · function

```
bool UJsonBlueprintFunctionLibrary::ToString(const FJsonObjectWrapper & JsonObject,FString & OutJsonString)
```

AST · строки 40–49

```
42 Если (!JsonObject.JsonObjectToString(OutJsonString))
44   Вызывает FFrame::KismetExecutionMessage(TEXT("Failed to convert JSON Object to string"), ELogVerbosity::Error)
45   Возвращает false
48 Возвращает true
```

<a id="sym-423329"></a>

## UJsonBlueprintFunctionLibrary::ToFile

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 51 · function

```
bool UJsonBlueprintFunctionLibrary::ToFile(const FJsonObjectWrapper & JsonObject,const FFilePath & File)
```

AST · строки 51–77

```
53 Если (!FPaths::DirectoryExists(FPaths::GetPath(File.FilePath)))
55   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Directory not found: %s"), *FPaths::GetPath(File.FilePath)), ELogVerbosity::Error)
56   Возвращает false
59 Если (File.FilePath.IsEmpty())
61   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("FileName cannot be empty")), ELogVerbosity::Error)
62   Возвращает false
65 Если (FString JsonString; ToString(JsonObject, JsonString))
67   Объявляет — const bool& bResult = FFileHelper::SaveStringToFile(JsonString, *File.FilePath);
68   Если (!bResult)
70     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Failed to save JSON to file. %s"), *JsonString), ELogVerbosity::Error)
73   Возвращает bResult
76 Возвращает false
```

<a id="sym-423330"></a>

## DEFINE_FUNCTION

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 79 · function

```
DEFINE_FUNCTION(UJsonBlueprintFunctionLibrary::execGetField)
```

AST · строки 79–122

```
81 Вызывает P_GET_STRUCT_REF(FJsonObjectWrapper, JsonObject)
82 Вызывает P_GET_PROPERTY(FStrProperty, FieldName)
84 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
85 Объявляет — FProperty* ValueProp = Stack.MostRecentProperty;
86 Объявляет — void* ValuePtr = Stack.MostRecentPropertyAddress;
88 Операция — P_FINISH
90 Если (!ValueProp || !ValuePtr)
92   Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("GetField_MissingOutputProperty", "Failed to resolve the output parameter for GetField.") );
96   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
99 Объявляет — bool bResult;
100 Если (FieldName.IsEmpty())
102   Объявляет — FStructProperty* StructProperty = static_cast<FStructProperty*>(ValueProp);
103   Если (!StructProperty)
105     Записывает в bResult значение false
106     Записывает в *StaticCast<bool*>(RESULT_PARAM) значение bResult
107     Завершает вызов без значения
110   Объявляет — P_NATIVE_BEGIN bResult = FJsonObjectConverter::JsonObjectToUStruct(JsonObject.JsonObject.ToSharedRef(), StructProperty->Struct, ValuePtr);
112   Объявляет — P_NATIVE_END *StaticCast<bool*>(RESULT_PARAM) = bResult;
114   Завершает вызов без значения
117 Объявляет — P_NATIVE_BEGIN bResult = JsonFieldToProperty(FieldName, JsonObject, ValueProp, ValuePtr);
119 Объявляет — P_NATIVE_END *static_cast<bool*>(RESULT_PARAM) = bResult;
```

<a id="sym-423331"></a>

## DEFINE_FUNCTION

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 124 · function

```
DEFINE_FUNCTION(UJsonBlueprintFunctionLibrary::execSetField)
```

AST с фрагментами · строки 124–179

```
126 Вызывает P_GET_STRUCT_REF(FJsonObjectWrapper, JsonObject)
127 Вызывает P_GET_PROPERTY(FStrProperty, FieldName)
129 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
130 Объявляет — FProperty* SourceProperty = Stack.MostRecentProperty;
131 Объявляет — void* SourceValuePtr = Stack.MostRecentPropertyAddress;
133 Операция — P_FINISH
135 Если (!SourceProperty || !SourceValuePtr)
137   Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("SetField_MissingInputProperty", "Failed to resolve the input parameter for SetField.") );
141   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
144 Объявляет — bool bResult;
145 Если (FieldName.IsEmpty())
147   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(SourceProperty);
148   Если (!StructProperty)
150     Записывает в bResult значение false
151     Записывает в *StaticCast<bool*>(RESULT_PARAM) значение bResult
152     Завершает вызов без значения
155   Объявляет — P_NATIVE_BEGIN bResult = FJsonObjectConverter::UStructToJsonObject(StructProperty->Struct, SourceValuePtr, JsonObject.JsonObject.ToSharedRef());
157   Операция — P_NATIVE_END
159 Иначе
161   Объявляет — P_NATIVE_BEGIN bResult = PropertyToJsonField(FieldName, SourceProperty, SourceValuePtr, JsonObject);
163   Операция — P_NATIVE_END
167 Вложенное определение — P_NATIVE_BEGIN
176 Объявляет — P_NATIVE_END *StaticCast<bool*>(RESULT_PARAM) = bResult;
```

<a id="sym-423332"></a>

## DEFINE_FUNCTION

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 181 · function

```
DEFINE_FUNCTION(UJsonBlueprintFunctionLibrary::execStructToJsonString)
```

AST · строки 181–214

```
183 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
184 Объявляет — FProperty* ValueProperty = Stack.MostRecentProperty;
185 Объявляет — void* ValuePtr = Stack.MostRecentPropertyAddress;
187 Вызывает PARAM_PASSED_BY_REF(OutJsonString, FStrProperty, FString)
189 Операция — P_FINISH
191 Если (!ValueProperty || !ValuePtr)
193   Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("StructToJsonString_MissingInputProperty", "Failed to resolve the input parameter for StructToJsonString.") );
197   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
200 Объявляет — bool bResult;
201 Объявляет — FStructProperty* const StructProperty = CastField<FStructProperty>(ValueProperty);
202 Если (!StructProperty)
204   Записывает в bResult значение false
205   Записывает в *StaticCast<bool*>(RESULT_PARAM) значение bResult
206   Завершает вызов без значения
209 Объявляет — P_NATIVE_BEGIN bResult = FJsonObjectConverter::UStructToJsonObjectString(StructProperty->Struct, ValuePtr, OutJsonString);
211 Объявляет — P_NATIVE_END *StaticCast<bool*>(RESULT_PARAM) = bResult;
```

<a id="sym-423333"></a>

## UJsonBlueprintFunctionLibrary::HasField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 216 · function

```
bool UJsonBlueprintFunctionLibrary::HasField(const FJsonObjectWrapper & JsonObject,const FString & FieldName)
```

Возвращает результат JsonObject.JsonObject->HasField с аргументами FieldName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает JsonObject.JsonObject->HasField(FieldName)
```

<a id="sym-423334"></a>

## UJsonBlueprintFunctionLibrary::GetFieldNames

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 221 · function

```
bool UJsonBlueprintFunctionLibrary::GetFieldNames(const FJsonObjectWrapper & JsonObject,TArray<FString> & FieldNames)
```

AST · строки 221–230

```
223 Вызывает FieldNames.Reserve(JsonObject.JsonObject->Values.Num())
224 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Field : JsonObject.JsonObject->Values)
226   Вызывает FieldNames.Add(FString(Field.Key))
229 Возвращает true
```

<a id="sym-423335"></a>

## UJsonBlueprintFunctionLibrary::JsonFieldToProperty

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 232 · function

```
bool UJsonBlueprintFunctionLibrary::JsonFieldToProperty(const FString & FieldName,const FJsonObjectWrapper & SourceObject,FProperty * TargetProperty,void * TargetValuePtr)
```

AST · строки 232–250

```
238 Вызывает check(SourceObject.JsonObject.IsValid())
239 Вызывает check(TargetProperty && TargetValuePtr)
242 Объявляет — const TSharedPtr<FJsonValue> JsonValue = SourceObject.JsonObject->TryGetField(FieldName);
243 Если (!JsonValue.IsValid())
245   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Field '%s' was not found on the provided JSON object."), *FieldName), ELogVerbosity::Warning)
246   Возвращает false
249 Возвращает FJsonObjectConverter::JsonValueToUProperty(JsonValue, TargetProperty, TargetValuePtr)
```

<a id="sym-423336"></a>

## UJsonBlueprintFunctionLibrary::PropertyToJsonField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintFunctionLibrary.cpp, строка 252 · function

```
bool UJsonBlueprintFunctionLibrary::PropertyToJsonField(const FString & FieldName,FProperty * SourceProperty,const void * SourceValuePtr,FJsonObjectWrapper & TargetObject)
```

AST · строки 252–267

```
258 Вызывает check(SourceProperty && SourceValuePtr)
260 Если (!TargetObject.JsonObject.IsValid())
262   Записывает в TargetObject.JsonObject значение MakeShared<FJsonObject>()
265 Вызывает TargetObject.JsonObject->SetField(FieldName, FJsonObjectConverter::UPropertyToJsonValue(SourceProperty, SourceValuePtr))
266 Возвращает true
```

<a id="sym-423337"></a>

## DEFINE_LOG_CATEGORY

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogJsonBlueprintUtilities)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-423338"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Private/JsonBlueprintLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogJsonBlueprintUtilities,VeryVerbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-423339"></a>

## UJsonBlueprintFunctionLibrary::FromString

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 20 · prototype

```
bool UJsonBlueprintFunctionLibrary::FromString(const FString & JsonString,FJsonObjectWrapper & OutJsonObject)
```

[Разбор связанной реализации](symbols-0424.md#sym-423326)

Комментарий исходника

```
Creates a JsonObject from the provided Json string.
```

<a id="sym-423340"></a>

## UJsonBlueprintFunctionLibrary::FromFile

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 24 · prototype

```
bool UJsonBlueprintFunctionLibrary::FromFile(const FFilePath & File,FJsonObjectWrapper & OutJsonObject)
```

[Разбор связанной реализации](symbols-0424.md#sym-423327)

Комментарий исходника

```
Creates a JsonObject from the provided Json file.
```

<a id="sym-423341"></a>

## UJsonBlueprintFunctionLibrary::ToString

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 28 · prototype

```
bool UJsonBlueprintFunctionLibrary::ToString(const FJsonObjectWrapper & JsonObject,FString & OutJsonString)
```

[Разбор связанной реализации](symbols-0424.md#sym-423328)

Комментарий исходника

```
Creates a Json string from the provided JsonObject.
```

<a id="sym-423342"></a>

## UJsonBlueprintFunctionLibrary::ToFile

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 32 · prototype

```
bool UJsonBlueprintFunctionLibrary::ToFile(const FJsonObjectWrapper & JsonObject,const FFilePath & File)
```

[Разбор связанной реализации](symbols-0424.md#sym-423329)

Комментарий исходника

```
Creates a file from the provided JsonObject.
```

<a id="sym-423343"></a>

## UJsonBlueprintFunctionLibrary::GetField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 36 · prototype

```
bool UJsonBlueprintFunctionLibrary::GetField(const FJsonObjectWrapper & JsonObject,const FString & FieldName,int32 & OutValue)
```

Комментарий исходника

```
Gets the value of the specified field.
```

<a id="sym-423344"></a>

## UJsonBlueprintFunctionLibrary::DECLARE_FUNCTION

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 37 · prototype

```
UJsonBlueprintFunctionLibrary::DECLARE_FUNCTION(execGetField)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-423345"></a>

## UJsonBlueprintFunctionLibrary::SetField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 41 · prototype

```
bool UJsonBlueprintFunctionLibrary::SetField(const FJsonObjectWrapper & JsonObject,const FString & FieldName,const int32 & Value)
```

Комментарий исходника

```
Adds (new) or sets (existing) the value of the specified field.
```

<a id="sym-423346"></a>

## UJsonBlueprintFunctionLibrary::DECLARE_FUNCTION

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 42 · prototype

```
UJsonBlueprintFunctionLibrary::DECLARE_FUNCTION(execSetField)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-423347"></a>

## UJsonBlueprintFunctionLibrary::StructToJsonString

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 45 · prototype

```
bool UJsonBlueprintFunctionLibrary::StructToJsonString(const int32 & Struct,FString & OutJsonString)
```

Реализация для этой записи пока не установлена.

<a id="sym-423348"></a>

## UJsonBlueprintFunctionLibrary::DECLARE_FUNCTION

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 46 · prototype

```
UJsonBlueprintFunctionLibrary::DECLARE_FUNCTION(execStructToJsonString)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-423349"></a>

## UJsonBlueprintFunctionLibrary::HasField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 50 · prototype

```
bool UJsonBlueprintFunctionLibrary::HasField(const FJsonObjectWrapper & JsonObject,const FString & FieldName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423333)

Комментарий исходника

```
Checks if the field exists on the object.
```

<a id="sym-423350"></a>

## UJsonBlueprintFunctionLibrary::GetFieldNames

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 54 · prototype

```
bool UJsonBlueprintFunctionLibrary::GetFieldNames(const FJsonObjectWrapper & JsonObject,TArray<FString> & FieldNames)
```

[Разбор связанной реализации](symbols-0424.md#sym-423334)

Комментарий исходника

```
Gets all field names on the JsonObject
```

<a id="sym-423351"></a>

## UJsonBlueprintFunctionLibrary::JsonFieldToProperty

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 58 · prototype

```
bool UJsonBlueprintFunctionLibrary::JsonFieldToProperty(const FString & FieldName,const FJsonObjectWrapper & SourceObject,FProperty * TargetProperty,void * TargetValuePtr)
```

[Разбор связанной реализации](symbols-0424.md#sym-423335)

Комментарий исходника

```
FieldName only used for logging, SrcValue should be the resolved field.
```

<a id="sym-423352"></a>

## UJsonBlueprintFunctionLibrary::PropertyToJsonField

Plugins/JsonBlueprintUtilities/Source/JsonBlueprintUtilities/Public/JsonBlueprintFunctionLibrary.h, строка 61 · prototype

```
bool UJsonBlueprintFunctionLibrary::PropertyToJsonField(const FString & FieldName,FProperty * SourceProperty,const void * SourceValuePtr,FJsonObjectWrapper & TargetObject)
```

[Разбор связанной реализации](symbols-0424.md#sym-423336)

Комментарий исходника

```
If FieldName empty, Object created as root, or created with name "Value" otherwise.
```

<a id="sym-423353"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLWIEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-423354"></a>

## FLightWeightInstancesEditorModule::StartupModule

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 23 · function

```
void FLightWeightInstancesEditorModule::StartupModule()
```

Передаёт управление AddLevelViewportMenuExtender без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–27

```
26 Вызывает AddLevelViewportMenuExtender()
```

<a id="sym-423355"></a>

## FLightWeightInstancesEditorModule::ShutdownModule

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 29 · function

```
void FLightWeightInstancesEditorModule::ShutdownModule()
```

Передаёт управление RemoveLevelViewportMenuExtender без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–33

```
32 Вызывает RemoveLevelViewportMenuExtender()
```

<a id="sym-423356"></a>

## FLightWeightInstancesEditorModule::AddLevelViewportMenuExtender

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 35 · function

```
void FLightWeightInstancesEditorModule::AddLevelViewportMenuExtender()
```

AST · строки 35–47

```
37 Ветка препроцессора — #if WITH_EDITOR
38   Если (!IsRunningGame())
40     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
41     Объявляет — auto& MenuExtenders = LevelEditorModule.GetAllLevelViewportContextMenuExtenders();
43     Вызывает MenuExtenders.Add(DelegateType::CreateRaw(this, &FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender))
44     Записывает в LevelViewportExtenderHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-423357"></a>

## FLightWeightInstancesEditorModule::RemoveLevelViewportMenuExtender

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 49 · function

```
void FLightWeightInstancesEditorModule::RemoveLevelViewportMenuExtender()
```

AST · строки 49–61

```
51 Ветка препроцессора — #if WITH_EDITOR
52   Если (LevelViewportExtenderHandle.IsValid())
54     Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor");
55     Если (LevelEditorModule)
57       Вызывает LevelEditorModule->GetAllLevelViewportContextMenuExtenders().RemoveAll([this](const DelegateType& In) { return In.GetHandle() == LevelViewportExtenderHandle; })
```

<a id="sym-423358"></a>

## FLightWeightInstancesEditorModule::RemoveLevelViewportMenuExtender::__anonfcdb377c0102

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 57 · function

```
FLightWeightInstancesEditorModule::RemoveLevelViewportMenuExtender::__anonfcdb377c0102(const DelegateType& In)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [this]
57 Возвращает In.GetHandle() == LevelViewportExtenderHandle
```

<a id="sym-423359"></a>

## FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 64 · function

```
TSharedRef<FExtender> FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender(const TSharedRef<FUICommandList> CommandList,const TArray<AActor * > InActors)
```

AST · строки 64–102

```
66 Объявляет — TSharedRef<FExtender> Extender = MakeShareable(new FExtender);
68 Перебор — for (AActor* Actor : InActors)
70   Если (Actor->GetClass() != InActors[0]->GetClass())
72     Вызывает UE_LOGF(LogLWIEditor, Warning, "Unable to convert actors of multiple types to light weight instances")
73     Возвращает Extender
77 Если (InActors.Num() > 0)
79   Объявляет — FText ActorName = InActors.Num() == 1 ? FText::Format(LOCTEXT("ActorNameSingular", "\"{0}\""), FText::FromString(InActors[0]->GetActorLabel())) : LOCTEXT("ActorNamePlural", "Actors");
81   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
82   Объявляет — TSharedRef<FUICommandList> LevelEditorCommandBindings = LevelEditor.GetGlobalLevelEditorActions();
85   Вызывает Extender->AddMenuExtension("ActorConvert", EExtensionHook::After, LevelEditorCommandBindings, FMenuExtensionDelegate::CreateLambda( [this, ActorName, InActors](FMenuBuilder& MenuBuilder) { // We can only convert to an LWI if we didn't select an LWI const bool bCanExecute = !InActors[0]->GetClass()->IsChildOf(ADEPRECATED_LightWeightInstanceManager::StaticClass()); MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ConvertSelectedActorsToLWIsText", "(DEPRECATED) Convert {0} To Light Weight Instances"), ActorName), LOCTEXT("ConvertSelectedActorsToLWIsTooltip", "(DEPRECATED) Convert the selected actors to light weight instances."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"), FUIAction( FExecuteAction::CreateRaw(this, &FLightWeightInstancesEditorModule::ConvertActorsToLWIsUIAction, InActors), FCanExecuteAction::CreateLambda([bCanExecute]() { return bCanExecute; })) ); }) )
101 Возвращает Extender
```

<a id="sym-423360"></a>

## FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender::__anonfcdb377c0202

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 86 · function

```
FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender::__anonfcdb377c0202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 86–98

```
86 Захват лямбды — [this, ActorName, InActors]
88 Объявляет — const bool bCanExecute = !InActors[0]->GetClass()->IsChildOf(ADEPRECATED_LightWeightInstanceManager::StaticClass());
90 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("ConvertSelectedActorsToLWIsText", "(DEPRECATED) Convert {0} To Light Weight Instances"), ActorName), LOCTEXT("ConvertSelectedActorsToLWIsTooltip", "(DEPRECATED) Convert the selected actors to light weight instances."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"), FUIAction( FExecuteAction::CreateRaw(this, &FLightWeightInstancesEditorModule::ConvertActorsToLWIsUIAction, InActors), FCanExecuteAction::CreateLambda([bCanExecute]() { return bCanExecute; })) )
```

<a id="sym-423361"></a>

## FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender::__anonfcdb377c0202::__anonfcdb377c0302

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 96 · function

```
FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender::__anonfcdb377c0202::__anonfcdb377c0302()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [bCanExecute]
96 Возвращает bCanExecute
```

<a id="sym-423362"></a>

## FLightWeightInstancesEditorModule::ConvertActorsToLWIsUIAction

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Private/LightWeightInstancesEditor.cpp, строка 104 · function

```
void FLightWeightInstancesEditorModule::ConvertActorsToLWIsUIAction(const TArray<AActor * > InActors) const
```

AST · строки 104–128

```
106 Если (InActors.IsEmpty() || InActors[0] == nullptr)
108   Вызывает UE_LOGF(LogLWIEditor, Log, "Unable to convert unspecified actors to light weight instances")
109   Завершает вызов без значения
112 Перебор — for (AActor* Actor : InActors)
115   Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances = Actor->GetDataLayerInstances();
116   Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerInstances.Num() > 0 ? DataLayerInstances[0] : nullptr;
118   Объявляет — ADEPRECATED_LightWeightInstanceManager* Manager = FLightWeightInstanceSubsystem::Get().FindOrAddLightWeightInstanceManager(*Actor->GetClass(), *Actor->GetWorld(), Actor->GetActorLocation(), DataLayerInstance);
119   Вызывает check(Manager)
121   Если (UDataLayerEditorSubsystem* DataLayerEditor = UDataLayerEditorSubsystem::Get())
123     Вызывает DataLayerEditor->OnActorDataLayersChanged().Broadcast(Manager)
126   Вызывает Manager->ConvertActorToLightWeightInstance(Actor)
```

<a id="sym-423363"></a>

## FLightWeightInstancesEditorModule::StartupModule

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Public/LightWeightInstancesEditor.h, строка 19 · prototype

```
void FLightWeightInstancesEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0424.md#sym-423354)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-423364"></a>

## FLightWeightInstancesEditorModule::ShutdownModule

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Public/LightWeightInstancesEditor.h, строка 20 · prototype

```
void FLightWeightInstancesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0424.md#sym-423355)

<a id="sym-423365"></a>

## FLightWeightInstancesEditorModule::AddLevelViewportMenuExtender

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Public/LightWeightInstancesEditor.h, строка 24 · prototype

```
void FLightWeightInstancesEditorModule::AddLevelViewportMenuExtender()
```

[Разбор связанной реализации](symbols-0424.md#sym-423356)

Комментарий исходника

```
Adds new menu options related to LWIs
```

<a id="sym-423366"></a>

## FLightWeightInstancesEditorModule::RemoveLevelViewportMenuExtender

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Public/LightWeightInstancesEditor.h, строка 27 · prototype

```
void FLightWeightInstancesEditorModule::RemoveLevelViewportMenuExtender()
```

[Разбор связанной реализации](symbols-0424.md#sym-423357)

Комментарий исходника

```
Cleanup menu options related to LWIs
```

<a id="sym-423367"></a>

## FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Public/LightWeightInstancesEditor.h, строка 30 · prototype

```
TSharedRef<FExtender> FLightWeightInstancesEditorModule::CreateLevelViewportContextMenuExtender(const TSharedRef<FUICommandList> CommandList,const TArray<AActor * > InActors)
```

[Разбор связанной реализации](symbols-0424.md#sym-423359)

<a id="sym-423368"></a>

## FLightWeightInstancesEditorModule::ConvertActorsToLWIsUIAction

Plugins/LightWeightInstancesEditor/Source/LightWeightInstancesEditor/Public/LightWeightInstancesEditor.h, строка 33 · prototype

```
void FLightWeightInstancesEditorModule::ConvertActorsToLWIsUIAction(const TArray<AActor * > InActors) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423362)

Комментарий исходника

```
Converts InActors to light weight instances. InActors must all be the same type or conversion won't occur
```

<a id="sym-423369"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::OnAnalysisBegin

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.cpp, строка 12 · function

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

Передаёт управление UE::Mass::Trace::SetupMassTraceAnalysis с аргументами InSession. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает UE::Mass::Trace::SetupMassTraceAnalysis(InSession)
```

<a id="sym-423370"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::GetModuleInfo

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.cpp, строка 17 · function

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 17–21

```
19 Записывает в OutModuleInfo.Name значение TEXT("MassInsightsProvider")
20 Записывает в OutModuleInfo.DisplayName значение TEXT("MassInsights")
```

<a id="sym-423371"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::GetLoggers

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.cpp, строка 23 · function

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 23–26

```
25 Вызывает OutLoggers.Add(TEXT("MassTrace"))
```

<a id="sym-423372"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::StartupModule

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.cpp, строка 28 · function

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::StartupModule()
```

AST · строки 28–31

```
30 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, this)
```

<a id="sym-423373"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::ShutdownModule

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.cpp, строка 33 · function

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::ShutdownModule()
```

AST · строки 33–36

```
35 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, this)
```

<a id="sym-423374"></a>

## IMPLEMENT_MODULE

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.cpp, строка 40 · prototype

```
IMPLEMENT_MODULE(MassInsightsAnalysis::FMassInsightsAnalysisModule,MassInsightsAnalysis)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-423375"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::StartupModule

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.h, строка 18 · prototype

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::StartupModule()
```

[Разбор связанной реализации](symbols-0424.md#sym-423372)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-423376"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::ShutdownModule

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.h, строка 19 · prototype

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0424.md#sym-423373)

<a id="sym-423377"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::GetModuleInfo

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.h, строка 24 · prototype

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0424.md#sym-423370)

Комментарий исходника

```
~ Begin TraceServices::IModule interface
```

<a id="sym-423378"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::GetLoggers

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.h, строка 25 · prototype

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0424.md#sym-423371)

<a id="sym-423379"></a>

## MassInsightsAnalysis::FMassInsightsAnalysisModule::OnAnalysisBegin

Plugins/MassInsights/Source/MassInsightsAnalysis/Private/MassInsightsAnalysisModule.h, строка 26 · prototype

```
void MassInsightsAnalysis::FMassInsightsAnalysisModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0424.md#sym-423369)

<a id="sym-423380"></a>

## MassInsightsUI::FMassInsightsViewCommands::FMassInsightsViewCommands

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 35 · function

```
MassInsightsUI::FMassInsightsViewCommands::FMassInsightsViewCommands()
```

AST · строки 35–42

```
36 Инициализирует — : TCommands<FMassInsightsViewCommands>( TEXT("FMassInsightsViewCommands"), NSLOCTEXT("Contexts", "FMassInsightsViewCommands", "Insights - Timing View - Mass Processor"), NAME_None, TEXT("InsightsStyle"))
41 Пустое тело функции.
```

<a id="sym-423381"></a>

## MassInsightsUI::FMassInsightsViewCommands::~FMassInsightsViewCommands

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 46 · function

```
MassInsightsUI::FMassInsightsViewCommands::~FMassInsightsViewCommands()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-423382"></a>

## MassInsightsUI::FMassInsightsViewCommands::RegisterCommands

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 53 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void MassInsightsUI::FMassInsightsViewCommands::RegisterCommands()
```

AST · строки 53–60

```
55 Вызывает UI_COMMAND(ShowHideRegionTrack, "Mass Processor Phase Tracks", "Shows/hides the Tracks demarcating the begin and end of MassProcessor phases.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Y))
```

<a id="sym-423383"></a>

## MassInsightsUI::FMassInsightsSharedState::OnBeginSession

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 65 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void MassInsightsUI::FMassInsightsSharedState::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 65–69

```
67 Вызывает BindCommands()
68 Вызывает MassInsightsTrack.Reset()
```

<a id="sym-423384"></a>

## MassInsightsUI::FMassInsightsSharedState::OnEndSession

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 73 · function

```
void MassInsightsUI::FMassInsightsSharedState::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

Передаёт управление MassInsightsTrack.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает MassInsightsTrack.Reset()
```

<a id="sym-423385"></a>

## MassInsightsUI::FMassInsightsSharedState::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 80 · function

```
void MassInsightsUI::FMassInsightsSharedState::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 80–95

```
83 Если (!MassInsightsTrack.IsValid())
85   Записывает в MassInsightsTrack значение MakeShared<FMassInsightsTrack>(*this)
86   Вызывает MassInsightsTrack->SetOrder(FTimingTrackOrder::First)
87   Вызывает MassInsightsTrack->SetVisibilityFlag(true)
88   Вызывает InSession.AddScrollableTrack(MassInsightsTrack)
91 Если (TSharedPtr<MassInsights::SMassInsightsAnalysisTab> Analysis = FMassInsightsUIModule::Get().GetAnalysisTab())
93   Вызывает Analysis->SetSession(&InSession, &InAnalysisSession)
```

<a id="sym-423386"></a>

## MassInsightsUI::FMassInsightsSharedState::ShowHideRegionsTrack

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 99 · function

```
void MassInsightsUI::FMassInsightsSharedState::ShowHideRegionsTrack()
```

AST · строки 99–112

```
101 Записывает в bShowHideRegionsTrack значение !bShowHideRegionsTrack
103 Если (MassInsightsTrack.IsValid())
105   Вызывает MassInsightsTrack->SetVisibilityFlag(bShowHideRegionsTrack)
108 Если (bShowHideRegionsTrack)
110   Вызывает MassInsightsTrack->SetDirtyFlag()
```

<a id="sym-423387"></a>

## MassInsightsUI::FMassInsightsSharedState::ExtendOtherTracksFilterMenu

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 116 · function

```
void MassInsightsUI::FMassInsightsSharedState::ExtendOtherTracksFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 116–122

```
119 Вызывает InOutMenuBuilder.BeginSection("Mass Processor Regions", LOCTEXT("ContextMenu_Section_Regions", "Mass Processor Regions"))
120 Вызывает InOutMenuBuilder.AddMenuEntry(FMassInsightsViewCommands::Get().ShowHideRegionTrack)
121 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-423388"></a>

## MassInsightsUI::FMassInsightsSharedState::BindCommands

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 126 · function

```
void MassInsightsUI::FMassInsightsSharedState::BindCommands()
```

Передаёт управление FMassInsightsViewCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает FMassInsightsViewCommands::Register()
```

<a id="sym-423389"></a>

## MassInsightsUI::INSIGHTS_IMPLEMENT_RTTI

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 133 · function

```
MassInsightsUI::INSIGHTS_IMPLEMENT_RTTI(FMassInsightsTrack)
```

Границы Ctags · строки 133–140

```
138 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
139 Записывает в AnalysisSession значение UnrealInsightsModule.GetAnalysisSession()
```

<a id="sym-423390"></a>

## MassInsightsUI::FMassInsightsTrack::~FMassInsightsTrack

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 142 · function

```
MassInsightsUI::FMassInsightsTrack::~FMassInsightsTrack()
```

AST · строки 142–144

```
143 Пустое тело функции.
```

<a id="sym-423391"></a>

## MassInsightsUI::FMassInsightsTrack::BuildContextMenu

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 146 · function

```
void MassInsightsUI::FMassInsightsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

Передаёт управление FTimingEventsTrack::BuildContextMenu с аргументами MenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает FTimingEventsTrack::BuildContextMenu(MenuBuilder)
```

<a id="sym-423392"></a>

## MassInsightsUI::FMassInsightsTrack::InitTooltip

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 153 · function

```
void MassInsightsUI::FMassInsightsTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 153–180

```
155 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FTimingEvent>())
157   Объявляет — const FTimingEvent& TooltipEvent = InTooltipEvent.As<FTimingEvent>();
159   Объявляет — auto MatchEvent = [this, &TooltipEvent](double InStartTime, double InEndTime, uint32 InDepth) { return InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime(); };
166   Объявляет — FTimingEventSearchParameters SearchParameters(TooltipEvent.GetStartTime(), TooltipEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch, MatchEvent);
167   Вызывает FindRegionEvent(SearchParameters, [this, &InOutTooltip, &TooltipEvent] ( double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const UE::Mass::Trace::FRegion& InRegion) { InOutTooltip.Reset(); InOutTooltip.AddTitle(InRegion.Text, FLinearColor::White); InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), UE::Insights::FormatTimeAuto(InRegion.EndTime-InRegion.BeginTime)); InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), FString::FromInt(InRegion.Depth)); InOutTooltip.UpdateLayout(); })
```

<a id="sym-423393"></a>

## MassInsightsUI::FMassInsightsTrack::InitTooltip::__anonce4173010102

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 160 · function

```
MassInsightsUI::FMassInsightsTrack::InitTooltip::__anonce4173010102(double InStartTime, double InEndTime, uint32 InDepth)
```

Лямбда AST · строки 160–164

```
159 Захват лямбды — [this, &TooltipEvent]
161 Возвращает InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime()
```

<a id="sym-423394"></a>

## MassInsightsUI::FMassInsightsTrack::InitTooltip::__anonce4173010202

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 172 · function

```
MassInsightsUI::FMassInsightsTrack::InitTooltip::__anonce4173010202( double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const UE::Mass::Trace::FRegion& InRegion)
```

Лямбда AST · строки 172–178

```
167 Захват лямбды — [this, &InOutTooltip, &TooltipEvent]
173 Вызывает InOutTooltip.Reset()
174 Вызывает InOutTooltip.AddTitle(InRegion.Text, FLinearColor::White)
175 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), UE::Insights::FormatTimeAuto(InRegion.EndTime-InRegion.BeginTime))
176 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Depth:"), FString::FromInt(InRegion.Depth))
177 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-423395"></a>

## MassInsightsUI::FMassInsightsTrack::BuildDrawState

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 182 · function

```
void MassInsightsUI::FMassInsightsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 182–209

```
185 Объявляет — using namespace UE::Mass::Trace;
187 Если (AnalysisSession.IsValid())
189   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
191   Объявляет — const IMassTraceProvider& RegionProvider = ReadMassTraceProvider(*AnalysisSession);
192   Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
195   Объявляет — int32 CurDepth = 0;
196   Вызывает RegionProvider.EnumerateLanes([this, Viewport, &CurDepth, &Builder](const FRegionLane& Lane, const int32 Depth) { bool RegionHadEvents = false; Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth](const FRegion& Region) -> bool { RegionHadEvents = true; Builder.AddEvent(Region.BeginTime, Region.EndTime,CurDepth, Region.Text); return true; }); if (RegionHadEvents) CurDepth++; })
```

<a id="sym-423396"></a>

## MassInsightsUI::FMassInsightsTrack::BuildDrawState::__anonce4173010302

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 197 · function

```
MassInsightsUI::FMassInsightsTrack::BuildDrawState::__anonce4173010302(const FRegionLane& Lane, const int32 Depth)
```

Лямбда AST · строки 197–207

```
196 Захват лямбды — [this, Viewport, &CurDepth, &Builder]
198 Объявляет — bool RegionHadEvents = false;
199 Вызывает Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth](const FRegion& Region) -> bool { RegionHadEvents = true; Builder.AddEvent(Region.BeginTime, Region.EndTime,CurDepth, Region.Text); return true; })
206 Если (RegionHadEvents)
206   Операция — CurDepth++
```

<a id="sym-423397"></a>

## MassInsightsUI::FMassInsightsTrack::BuildDrawState::__anonce4173010302::__anonce4173010402

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 200 · function

```
bool MassInsightsUI::FMassInsightsTrack::BuildDrawState::__anonce4173010302::__anonce4173010402(const FRegion& Region)
```

Лямбда AST · строки 200–204

```
199 Захват лямбды — [&Builder, &RegionHadEvents, &CurDepth]
201 Записывает в RegionHadEvents значение true
202 Вызывает Builder.AddEvent(Region.BeginTime, Region.EndTime,CurDepth, Region.Text)
203 Возвращает true
```

<a id="sym-423398"></a>

## MassInsightsUI::FMassInsightsTrack::BuildFilteredDrawState

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 213 · function

```
void MassInsightsUI::FMassInsightsTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 213–262

```
215 Объявляет — using namespace UE::Mass::Trace;
217 Объявляет — const TSharedPtr<ITimingEventFilter> EventFilterPtr = Context.GetEventFilter();
218 Если (EventFilterPtr.IsValid() && EventFilterPtr->FilterTrack(*this))
220   Объявляет — bool bFilterOnlyByEventType = false;
221   Объявляет — TCHAR* FilterEventType = 0;
222   Если (EventFilterPtr->Is<FTimingEventFilterByEventType>())
224     Записывает в bFilterOnlyByEventType значение true
225     Объявляет — const FTimingEventFilterByEventType& EventFilter = EventFilterPtr->As<FTimingEventFilterByEventType>();
226     Записывает в FilterEventType значение reinterpret_cast<TCHAR*>(EventFilter.GetEventType())
229   Если (AnalysisSession.IsValid())
231     Объявляет — const IMassTraceProvider& RegionProvider = ReadMassTraceProvider(*AnalysisSession);
232     Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
234     Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
236     Если (bFilterOnlyByEventType)
238       Объявляет — int32 CurDepth = 0;
239       Вызывает RegionProvider.EnumerateLanes([this, Viewport, &CurDepth, &Builder, FilterEventType](const FRegionLane& Lane, const int32 Depth) { bool RegionHadEvents = false; Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth, FilterEventType](const FRegion& Region) -> bool { RegionHadEvents = true; if (Region.Text == FilterEventType) { Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Text); } return true; }); if (RegionHadEvents) CurDepth++; })
255     Иначе
```

<a id="sym-423399"></a>

## MassInsightsUI::FMassInsightsTrack::BuildFilteredDrawState::__anonce4173010502

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 240 · function

```
MassInsightsUI::FMassInsightsTrack::BuildFilteredDrawState::__anonce4173010502(const FRegionLane& Lane, const int32 Depth)
```

Лямбда AST · строки 240–253

```
239 Захват лямбды — [this, Viewport, &CurDepth, &Builder, FilterEventType]
241 Объявляет — bool RegionHadEvents = false;
242 Вызывает Lane.EnumerateRegions(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth, FilterEventType](const FRegion& Region) -> bool { RegionHadEvents = true; if (Region.Text == FilterEventType) { Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Text); } return true; })
252 Если (RegionHadEvents)
252   Операция — CurDepth++
```

<a id="sym-423400"></a>

## MassInsightsUI::FMassInsightsTrack::BuildFilteredDrawState::__anonce4173010502::__anonce4173010602

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 243 · function

```
bool MassInsightsUI::FMassInsightsTrack::BuildFilteredDrawState::__anonce4173010502::__anonce4173010602(const FRegion& Region)
```

Лямбда AST · строки 243–250

```
242 Захват лямбды — [&Builder, &RegionHadEvents, &CurDepth, FilterEventType]
244 Записывает в RegionHadEvents значение true
245 Если (Region.Text == FilterEventType)
247   Вызывает Builder.AddEvent(Region.BeginTime, Region.EndTime, CurDepth, Region.Text)
249 Возвращает true
```

<a id="sym-423401"></a>

## MassInsightsUI::FMassInsightsTrack::SearchEvent

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 266 · function

```
const TSharedPtr<const ITimingEvent> MassInsightsUI::FMassInsightsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 266–277

```
269 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
271 Вызывает FindRegionEvent(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const UE::Mass::Trace::FRegion& InEvent) { FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, reinterpret_cast<uint64>(InEvent.Text)); })
276 Возвращает FoundEvent
```

<a id="sym-423402"></a>

## MassInsightsUI::FMassInsightsTrack::SearchEvent::__anonce4173010702

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 272 · function

```
MassInsightsUI::FMassInsightsTrack::SearchEvent::__anonce4173010702(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const UE::Mass::Trace::FRegion& InEvent)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [this, &FoundEvent]
273 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, reinterpret_cast<uint64>(InEvent.Text))
```

<a id="sym-423403"></a>

## MassInsightsUI::FMassInsightsTrack::FindRegionEvent

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 281 · function

```
bool MassInsightsUI::FMassInsightsTrack::FindRegionEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const UE::Mass::Trace::FRegion &)> InFoundPredicate) const
```

AST · строки 281–320

```
284 Объявляет — using namespace UE::Mass::Trace;
286 Если (!AnalysisSession.IsValid())
288   Возвращает false
293 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession.Get());
294 Если (InParameters.StartTime > AnalysisSession->GetDurationSeconds())
296   Возвращает false
300 Возвращает TTimingEventSearch<FRegion>::Search( InParameters, [this](TTimingEventSearch<FRegion>::FContext& InContext) { const IMassTraceProvider& RegionProvider = ReadMassTraceProvider(*AnalysisSession); TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider); RegionProvider.EnumerateRegions(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](const FRegion& Region) { InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region); if (!InContext.ShouldContinueSearching()) { return false; } return true; }); }, TTimingEventSearch<FRegion>::NoMatch)
```

<a id="sym-423404"></a>

## MassInsightsUI::FMassInsightsTrack::FindRegionEvent::__anonce4173010802

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 303 · function

```
MassInsightsUI::FMassInsightsTrack::FindRegionEvent::__anonce4173010802(TTimingEventSearch<FRegion>::FContext& InContext)
```

Лямбда AST · строки 303–318

```
302 Захват лямбды — [this]
304 Объявляет — const IMassTraceProvider& RegionProvider = ReadMassTraceProvider(*AnalysisSession);
305 Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
307 Вызывает RegionProvider.EnumerateRegions(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](const FRegion& Region) { InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region); if (!InContext.ShouldContinueSearching()) { return false; } return true; })
```

<a id="sym-423405"></a>

## MassInsightsUI::FMassInsightsTrack::FindRegionEvent::__anonce4173010802::__anonce4173010902

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 308 · function

```
MassInsightsUI::FMassInsightsTrack::FindRegionEvent::__anonce4173010802::__anonce4173010902(const FRegion& Region)
```

Лямбда AST · строки 308–317

```
307 Захват лямбды — [&InContext]
309 Вызывает InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region)
311 Если (!InContext.ShouldContinueSearching())
313   Возвращает false
316 Возвращает true
```

<a id="sym-423406"></a>

## MassInsightsUI::FMassInsightsTrack::SetFilterConfigurator

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.cpp, строка 324 · function

```
void MassInsightsUI::FMassInsightsTrack::SetFilterConfigurator(TSharedPtr<UE::Insights::FFilterConfigurator> InFilterConfigurator)
```

AST · строки 324–331

```
326 Если (FilterConfigurator != InFilterConfigurator)
328   Записывает в FilterConfigurator значение InFilterConfigurator
329   Вызывает SetDirtyFlag()
```

<a id="sym-423407"></a>

## MassInsightsUI::FMassInsightsViewCommands::FMassInsightsViewCommands

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 24 · prototype

```
MassInsightsUI::FMassInsightsViewCommands::FMassInsightsViewCommands()
```

[Разбор связанной реализации](symbols-0424.md#sym-423380)

<a id="sym-423408"></a>

## MassInsightsUI::FMassInsightsViewCommands::RegisterCommands

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 26 · prototype

```
void MassInsightsUI::FMassInsightsViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-423409"></a>

## MassInsightsUI::FMassInsightsSharedState::~FMassInsightsSharedState

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 37 · prototype

```
MassInsightsUI::FMassInsightsSharedState::~FMassInsightsSharedState()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423410"></a>

## MassInsightsUI::FMassInsightsSharedState::OnBeginSession

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 42 · prototype

```
void MassInsightsUI::FMassInsightsSharedState::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

Реализация для этой записи пока не установлена.

<a id="sym-423411"></a>

## MassInsightsUI::FMassInsightsSharedState::OnEndSession

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 43 · prototype

```
void MassInsightsUI::FMassInsightsSharedState::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423384)

<a id="sym-423412"></a>

## MassInsightsUI::FMassInsightsSharedState::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 44 · prototype

```
void MassInsightsUI::FMassInsightsSharedState::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423385)

<a id="sym-423413"></a>

## MassInsightsUI::FMassInsightsSharedState::ExtendOtherTracksFilterMenu

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 45 · prototype

```
void MassInsightsUI::FMassInsightsSharedState::ExtendOtherTracksFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

[Разбор связанной реализации](symbols-0424.md#sym-423387)

<a id="sym-423414"></a>

## MassInsightsUI::FMassInsightsSharedState::ShowHideRegionsTrack

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 48 · prototype

```
void MassInsightsUI::FMassInsightsSharedState::ShowHideRegionsTrack()
```

[Разбор связанной реализации](symbols-0424.md#sym-423386)

<a id="sym-423415"></a>

## MassInsightsUI::FMassInsightsSharedState::IsRegionsTrackVisible

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 49 · function

```
bool MassInsightsUI::FMassInsightsSharedState::IsRegionsTrackVisible() const
```

AST · строки 49–49

```
49 Возвращает bShowHideRegionsTrack
```

<a id="sym-423416"></a>

## MassInsightsUI::FMassInsightsSharedState::BindCommands

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 51 · prototype

```
void MassInsightsUI::FMassInsightsSharedState::BindCommands()
```

[Разбор связанной реализации](symbols-0424.md#sym-423388)

<a id="sym-423417"></a>

## MassInsightsUI::FMassInsightsTrack::FMassInsightsTrack

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 64 · prototype

```
MassInsightsUI::FMassInsightsTrack::FMassInsightsTrack(FMassInsightsSharedState & InSharedState)
```

Реализация для этой записи пока не установлена.

<a id="sym-423418"></a>

## MassInsightsUI::FMassInsightsTrack::BuildContextMenu

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 67 · prototype

```
void MassInsightsUI::FMassInsightsTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0424.md#sym-423391)

<a id="sym-423419"></a>

## MassInsightsUI::FMassInsightsTrack::InitTooltip

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 68 · prototype

```
void MassInsightsUI::FMassInsightsTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423392)

<a id="sym-423420"></a>

## MassInsightsUI::FMassInsightsTrack::SearchEvent

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 69 · prototype

```
const TSharedPtr<const ITimingEvent> MassInsightsUI::FMassInsightsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423401)

<a id="sym-423421"></a>

## MassInsightsUI::FMassInsightsTrack::BuildDrawState

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 70 · prototype

```
void MassInsightsUI::FMassInsightsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0424.md#sym-423395)

<a id="sym-423422"></a>

## MassInsightsUI::FMassInsightsTrack::BuildFilteredDrawState

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 71 · prototype

```
void MassInsightsUI::FMassInsightsTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0424.md#sym-423398)

<a id="sym-423423"></a>

## MassInsightsUI::FMassInsightsTrack::SetFilterConfigurator

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 72 · prototype

```
void MassInsightsUI::FMassInsightsTrack::SetFilterConfigurator(TSharedPtr<UE::Insights::FFilterConfigurator> InFilterConfigurator)
```

[Разбор связанной реализации](symbols-0424.md#sym-423406)

<a id="sym-423424"></a>

## MassInsightsUI::FMassInsightsTrack::FindRegionEvent

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsTimingTrack.h, строка 75 · prototype

```
bool MassInsightsUI::FMassInsightsTrack::FindRegionEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const UE::Mass::Trace::FRegion &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423403)

<a id="sym-423425"></a>

## MassInsights::FMassInsightsStyle::FMassInsightsStyle

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/MassInsightsStyle.h, строка 21 · function

```
MassInsights::FMassInsightsStyle::FMassInsightsStyle()
```

AST · строки 21–31

```
22 Инициализирует — : FSlateStyleSet("MassInsightsStyle")
24 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
25 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
26 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
28 Вызывает Set("MassProfiler.Icon.Small", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_stats_40x", FVector2D(16.0f, 16.0f)))
30 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-423426"></a>

## MassInsights::FMassInsightsStyle::Get

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/MassInsightsStyle.h, строка 33 · function

```
FMassInsightsStyle & MassInsights::FMassInsightsStyle::Get()
```

Границы Ctags · строки 33–37

```
35 Объявляет — static FMassInsightsStyle Inst;
36 Возвращает Inst
```

<a id="sym-423427"></a>

## MassInsights::FMassInsightsStyle::~FMassInsightsStyle

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/MassInsightsStyle.h, строка 39 · function

```
MassInsights::FMassInsightsStyle::~FMassInsightsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-423428"></a>

## MassInsightsUI::FTableCellFormatterTimeHMS::FormatValue

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/Common.cpp, строка 9 · function

```
FText MassInsightsUI::FTableCellFormatterTimeHMS::FormatValue(const TOptional<UE::Insights::FTableCellValue> & InValue) const
```

AST · строки 9–17

```
11 Если (InValue.IsSet())
13   Объявляет — const double Value = InValue.GetValue().Double;
14   Возвращает FText::FromString(UE::Insights::FormatTimeHMS(Value, UE::Insights::FTimeValue::Microsecond))
16 Возвращает FText()
```

<a id="sym-423429"></a>

## MassInsightsUI::DECLARE_DELEGATE_OneParam

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/Common.h, строка 10 · prototype

```
MassInsightsUI::DECLARE_DELEGATE_OneParam(FOnSelectedArchetype,uint64)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectedArchetype,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-423430"></a>

## MassInsightsUI::FTableCellFormatterTimeHMS::FormatValue

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/Common.h, строка 18 · prototype

```
FText MassInsightsUI::FTableCellFormatterTimeHMS::FormatValue(const TOptional<UE::Insights::FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423428)

<a id="sym-423431"></a>

## MassInsightsUI::SFragmentListRow::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 26 · function

```
MassInsightsUI::SFragmentListRow::SLATE_BEGIN_ARGS(SFragmentListRow)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-423432"></a>

## MassInsightsUI::SFragmentListRow::SLATE_ARGUMENT

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 27 · prototype

```
MassInsightsUI::SFragmentListRow::SLATE_ARGUMENT(const UE::Mass::Trace::FFragmentInfo *,FragmentInfo)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-423433"></a>

## MassInsightsUI::SFragmentListRow::GenerateWidgetForColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 31 · prototype

```
TSharedRef<SWidget> MassInsightsUI::SFragmentListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423435)

<a id="sym-423434"></a>

## MassInsightsUI::SFragmentListRow::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 36 · function

```
void MassInsightsUI::SFragmentListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 36–41

```
38 Записывает в FragmentInfo значение InArgs._FragmentInfo
39 Вызывает SetEnabled(true)
40 Вызывает SMultiColumnTableRow< TSharedPtr<SArchetypeDetails::FFragmentListEntry> >::Construct(Super::FArguments(), InOwnerTableView)
```

<a id="sym-423435"></a>

## MassInsightsUI::SFragmentListRow::GenerateWidgetForColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 43 · function

```
TSharedRef<SWidget> MassInsightsUI::SFragmentListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 43–93

```
45 Объявляет — using namespace UE::Mass::Trace;
47 Если (InColumnName == NAME_COLUMN_FragmentName)
49   Возвращает SNew( STextBlock ) .Text(FText::FromString(FragmentInfo->GetName()))
52 Иначе
52   Если (InColumnName == NAME_COLUMN_FragmentType)
55     Возвращает SNew(SButton) .Text_Lambda([this]() { switch (FragmentInfo->Type) { case EFragmentType::Fragment: return LOCTEXT("Fragment", "Fragment"); case EFragmentType::Tag: return LOCTEXT("Tag", "Tag"); case EFragmentType::Shared: return LOCTEXT("Shared", "Shared"); case EFragmentType::Sparse: return LOCTEXT("Sparse", "Sparse"); case EFragmentType::ConstShared: return LOCTEXT("ConstShared", "Const Shared"); case EFragmentType::SparseTag: return LOCTEXT("SparseTag", "Sparse Tag"); case EFragmentType::Unknown: // Fallthrough default: return LOCTEXT("Unknown", "Unknown"); } }) .ForegroundColor_Lambda( [this]() { switch (FragmentInfo->Type) { case EFragmentType::Fragment: return FColor(10, 120, 180); case EFragmentType::Sparse: return FColor(10, 160, 140); case EFragmentType::ConstShared: return FColor(140, 80, 180); case EFragmentType::SparseTag: return FColor(120, 140, 10); case EFragmentType::Tag: // Fallthrough case EFragmentType::Shared: // Fallthrough case EFragmentType::Unknown: // Fallthrough default: return FColor(90, 120, 10); } })
88   Иначе
90     Возвращает SNew( STextBlock ) .Text(FText::FromString(TEXT("-")))
```

<a id="sym-423436"></a>

## MassInsightsUI::SFragmentListRow::GenerateWidgetForColumn::__anonea9c32150102

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 57 · function

```
MassInsightsUI::SFragmentListRow::GenerateWidgetForColumn::__anonea9c32150102()
```

Лямбда AST · строки 57–70

```
56 Захват лямбды — [this]
58 Выбор ветви — switch (FragmentInfo->Type)
60   Ветка EFragmentType::Fragment
60     Возвращает LOCTEXT("Fragment", "Fragment")
61   Ветка EFragmentType::Tag
61     Возвращает LOCTEXT("Tag", "Tag")
62   Ветка EFragmentType::Shared
62     Возвращает LOCTEXT("Shared", "Shared")
63   Ветка EFragmentType::Sparse
63     Возвращает LOCTEXT("Sparse", "Sparse")
64   Ветка EFragmentType::ConstShared
64     Возвращает LOCTEXT("ConstShared", "Const Shared")
65   Ветка EFragmentType::SparseTag
65     Возвращает LOCTEXT("SparseTag", "Sparse Tag")
66   Ветка EFragmentType::Unknown
67   Ветка default
68     Возвращает LOCTEXT("Unknown", "Unknown")
```

<a id="sym-423437"></a>

## MassInsightsUI::SFragmentListRow::GenerateWidgetForColumn::__anonea9c32150202

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 73 · function

```
MassInsightsUI::SFragmentListRow::GenerateWidgetForColumn::__anonea9c32150202()
```

Лямбда AST · строки 73–86

```
72 Захват лямбды — [this]
74 Выбор ветви — switch (FragmentInfo->Type)
76   Ветка EFragmentType::Fragment
76     Возвращает FColor(10, 120, 180)
77   Ветка EFragmentType::Sparse
77     Возвращает FColor(10, 160, 140)
78   Ветка EFragmentType::ConstShared
78     Возвращает FColor(140, 80, 180)
79   Ветка EFragmentType::SparseTag
79     Возвращает FColor(120, 140, 10)
80   Ветка EFragmentType::Tag
81   Ветка EFragmentType::Shared
82   Ветка EFragmentType::Unknown
83   Ветка default
84     Возвращает FColor(90, 120, 10)
```

<a id="sym-423438"></a>

## MassInsightsUI::SArchetypeDetails::SArchetypeDetails

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 95 · function

```
MassInsightsUI::SArchetypeDetails::SArchetypeDetails()
```

AST · строки 95–98

```
96 Инициализирует — : Table(MakeShared<UE::Insights::FTable>())
97 Пустое тело функции.
```

<a id="sym-423439"></a>

## MassInsightsUI::SArchetypeDetails::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 100 · function

```
void MassInsightsUI::SArchetypeDetails::Construct(const FArguments & InArgs)
```

AST · строки 100–160

```
102 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
103 Объявляет — TSharedPtr<::Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager();
104 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
105 Записывает в Session значение CurrentSession
107 Операция — ChildSlot [ SAssignNew(ListView, STreeView<TSharedPtr<FFragmentListEntry>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&FilteredSortedFragmentList) .OnGetChildren(this, &SArchetypeDetails::TreeView_OnGetChildren) .OnGenerateRow(this, &SArchetypeDetails::TreeView_OnGenerateRow) .HeaderRow ( SAssignNew(HeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ]
121 Объявляет — TArray<TSharedRef<UE::Insights::FTableColumn>> Columns;
123 Объявляет — using namespace UE::Insights;
124 Объявляет — TSharedRef<UE::Insights::FTableColumn> ColumnRef = MakeShared<FTableColumn>(NAME_COLUMN_FragmentName);
125 Объявляет — FTableColumn& Column = *ColumnRef;
126 Вызывает Column.SetShortName(LOCTEXT("FragmentName", "Name"))
127 Вызывает Column.SetTitleName(LOCTEXT("FragmentName", "Name"))
128 Вызывает Column.SetDescription(LOCTEXT("FragmentName", "Name"))
129 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
130 Вызывает Column.SetInitialWidth(206.0f)
131 Вызывает Column.SetMinWidth(42.0f)
132 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
133 Вызывает Column.SetDataType(ETableCellDataType::Text)
134 Вызывает Columns.Add(ColumnRef)
137 Объявляет — using namespace UE::Insights;
138 Объявляет — TSharedRef<UE::Insights::FTableColumn> ColumnRef = MakeShared<FTableColumn>(NAME_COLUMN_FragmentType);
139 Объявляет — FTableColumn& Column = *ColumnRef;
140 Вызывает Column.SetShortName(LOCTEXT("FragmentType", "Type"))
141 Вызывает Column.SetTitleName(LOCTEXT("FragmentType", "Type"))
142 Вызывает Column.SetDescription(LOCTEXT("FragmentType", "Type"))
143 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
144 Вызывает Column.SetInitialWidth(206.0f)
145 Вызывает Column.SetMinWidth(42.0f)
146 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
147 Вызывает Column.SetDataType(ETableCellDataType::Text)
148 Вызывает Columns.Add(ColumnRef)
151 Вызывает Table->SetColumns(Columns)
153 Перебор — for (const TSharedRef<UE::Insights::FTableColumn>& ColumnRef : Table->GetColumns())
155   Если (ColumnRef->ShouldBeVisible())
157     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-423440"></a>

## MassInsightsUI::SArchetypeDetails::SetArchetype

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 162 · function

```
void MassInsightsUI::SArchetypeDetails::SetArchetype(uint64 InArchetypeID)
```

AST · строки 162–170

```
164 Если (ArchetypeID != InArchetypeID)
166   Записывает в ArchetypeID значение InArchetypeID
167   Записывает в bInvalidArchetype значение false
168   Записывает в bArchetypeDirty значение true
```

<a id="sym-423441"></a>

## MassInsightsUI::SArchetypeDetails::TreeView_OnGenerateRow

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 172 · function

```
TSharedRef<ITableRow> MassInsightsUI::SArchetypeDetails::TreeView_OnGenerateRow(TSharedPtr<FFragmentListEntry> NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 172–176

```
174 Объявляет — TSharedRef<ITableRow> TableRow = SNew(SFragmentListRow, OwnerTable).FragmentInfo(NodePtr->Fragment);
175 Возвращает TableRow
```

<a id="sym-423442"></a>

## MassInsightsUI::SArchetypeDetails::TreeView_OnGetChildren

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 178 · function

```
void MassInsightsUI::SArchetypeDetails::TreeView_OnGetChildren(TSharedPtr<FFragmentListEntry> InParent,TArray<TSharedPtr<FFragmentListEntry>> & OutChildren)
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-423443"></a>

## MassInsightsUI::SArchetypeDetails::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 182 · function

```
void MassInsightsUI::SArchetypeDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 182–232

```
184 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
186 Объявляет — using namespace UE::Mass::Trace;
187 Если (bArchetypeDirty && Session.IsValid())
190   Записывает в bArchetypeDirty значение false
191   Записывает в bSortingDirty значение true
192   Вызывает FragmentListData.Reset()
194   Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*Session);
196   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider);
198   Объявляет — const FArchetypeInfo* ArchetypeInfo = Provider.FindArchetypeById(ArchetypeID);
199   Если (ArchetypeInfo != nullptr)
201     Цикл — for (int32 Index = 0; Index < ArchetypeInfo->Fragments.Num(); Index++)
203       Вызывает FragmentListData.Emplace(MakeShared<FFragmentListEntry>( FFragmentListEntry { .Fragment = ArchetypeInfo->Fragments[Index] }))
213 Если (bSortingDirty)
215   Записывает в bSortingDirty значение false
216   Вызывает FilteredSortedFragmentList.Reset()
219   Вызывает FilteredSortedFragmentList.Append(FragmentListData)
220   Вызывает Algo::Sort(FilteredSortedFragmentList, [](const TSharedPtr<FFragmentListEntry>& Lhs, const TSharedPtr<FFragmentListEntry>& Rhs) { if (Lhs->Fragment->Type == Rhs->Fragment->Type) { return Lhs->Fragment->Name < Rhs->Fragment->Name; } return Lhs->Fragment->Type < Rhs->Fragment->Type; })
229   Вызывает ListView.Pin()->RebuildList()
```

<a id="sym-423444"></a>

## MassInsightsUI::SArchetypeDetails::Tick::__anonea9c32150302

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 221 · function

```
MassInsightsUI::SArchetypeDetails::Tick::__anonea9c32150302(const TSharedPtr<FFragmentListEntry>& Lhs, const TSharedPtr<FFragmentListEntry>& Rhs)
```

Лямбда AST · строки 221–227

```
220 Захват лямбды — []
222 Если (Lhs->Fragment->Type == Rhs->Fragment->Type)
224   Возвращает Lhs->Fragment->Name < Rhs->Fragment->Name
226 Возвращает Lhs->Fragment->Type < Rhs->Fragment->Type
```

<a id="sym-423445"></a>

## MassInsightsUI::SArchetypeDetails::ShowColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 234 · function

```
void MassInsightsUI::SArchetypeDetails::ShowColumn(const FName ColumnId)
```

AST · строки 234–279

```
236 Объявляет — UE::Insights::FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
237 Вызывает Column.Show()
239 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
240 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .FillWidth(Column.GetInitialWidth()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this, ColumnID = Column.GetId()]()->FText { const UE::Insights::FTableColumn& Column = *Table->FindColumnChecked(ColumnID); return Column.GetShortName(); }) ] ]
265 Объявляет — int32 ColumnIndex = 0;
266 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
267 Объявляет — const int32 NumColumns = HeaderRow->GetColumns().Num();
268 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
270   Объявляет — const SHeaderRow::FColumn& CurrentColumn = HeaderRow->GetColumns()[ColumnIndex];
271   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
272   Если (NewColumnPosition < CurrentColumnPosition)
274     Выходит из ближайшего цикла или switch — break;
278 Вызывает HeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-423446"></a>

## MassInsightsUI::SArchetypeDetails::ShowColumn::__anonea9c32150402

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.cpp, строка 258 · function

```
FText MassInsightsUI::SArchetypeDetails::ShowColumn::__anonea9c32150402()
```

Лямбда AST · строки 258–261

```
257 Захват лямбды — [this, ColumnID = Column.GetId()]
259 Объявляет — const UE::Insights::FTableColumn& Column = *Table->FindColumnChecked(ColumnID);
260 Возвращает Column.GetShortName()
```

<a id="sym-423447"></a>

## MassInsightsUI::SArchetypeDetails::SArchetypeDetails

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.h, строка 28 · prototype

```
MassInsightsUI::SArchetypeDetails::SArchetypeDetails()
```

[Разбор связанной реализации](symbols-0424.md#sym-423438)

<a id="sym-423448"></a>

## MassInsightsUI::SArchetypeDetails::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.h, строка 29 · function

```
MassInsightsUI::SArchetypeDetails::SLATE_BEGIN_ARGS(SArchetypeDetails)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-423449"></a>

## MassInsightsUI::SArchetypeDetails::SLATE_END_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.h, строка 31 · prototype

```
MassInsightsUI::SArchetypeDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-423450"></a>

## MassInsightsUI::SArchetypeDetails::SetArchetype

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.h, строка 34 · prototype

```
void MassInsightsUI::SArchetypeDetails::SetArchetype(uint64 ArchetypeID)
```

[Разбор связанной реализации](symbols-0424.md#sym-423440)

<a id="sym-423451"></a>

## MassInsightsUI::SArchetypeDetails::TreeView_OnGenerateRow

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.h, строка 42 · prototype

```
TSharedRef<ITableRow> MassInsightsUI::SArchetypeDetails::TreeView_OnGenerateRow(TSharedPtr<FFragmentListEntry> NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0424.md#sym-423441)

<a id="sym-423452"></a>

## MassInsightsUI::SArchetypeDetails::TreeView_OnGetChildren

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.h, строка 43 · prototype

```
void MassInsightsUI::SArchetypeDetails::TreeView_OnGetChildren(TSharedPtr<FFragmentListEntry> InParent,TArray<TSharedPtr<FFragmentListEntry>> & OutChildren)
```

[Разбор связанной реализации](symbols-0424.md#sym-423442)

<a id="sym-423453"></a>

## MassInsightsUI::SArchetypeDetails::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.h, строка 45 · prototype

```
void MassInsightsUI::SArchetypeDetails::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0424.md#sym-423443)

<a id="sym-423454"></a>

## MassInsightsUI::SArchetypeDetails::ShowColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SArchetypeDetails.h, строка 46 · prototype

```
void MassInsightsUI::SArchetypeDetails::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0424.md#sym-423445)

<a id="sym-423455"></a>

## MassInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 28 · function

```
MassInsights::INSIGHTS_IMPLEMENT_RTTI(FEntityEventAggregateRecordHandle)
```

Границы Ctags · строки 28–34

```
33 Пустое тело функции.
```

<a id="sym-423456"></a>

## MassInsights::FEntityEventAggregateRecordHandle::GetDisplayName

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 36 · function

```
const FText MassInsights::FEntityEventAggregateRecordHandle::GetDisplayName() const
```

AST · строки 36–39

```
38 Возвращает FText::FromString(FString::Printf(TEXT("record_%d"), RecordIndex))
```

<a id="sym-423457"></a>

## MassInsights::FEntityEventAggregateRecordHandle::GetRecordIndex

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 41 · function

```
int32 MassInsights::FEntityEventAggregateRecordHandle::GetRecordIndex() const
```

AST · строки 41–44

```
43 Возвращает RecordIndex
```

<a id="sym-423458"></a>

## MassInsights::SEntityEventAggregationTableView::TAggregationRecordMemberAccessor::TAggregationRecordMemberAccessor

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 56 · function

```
MassInsights::SEntityEventAggregationTableView::TAggregationRecordMemberAccessor::TAggregationRecordMemberAccessor(MemberPtr InPtr,const TArray<FEntityEventAggregationNode> & InEventAggregationRecords)
```

AST · строки 56–59

```
57 Инициализирует — : Ptr(InPtr) , EventAggregationRecords(InEventAggregationRecords)
59 Пустое тело функции.
```

<a id="sym-423459"></a>

## MassInsights::SEntityEventAggregationTableView::TAggregationRecordMemberAccessor::GetValue

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 61 · function

```
const TOptional<FTableCellValue> MassInsights::SEntityEventAggregationTableView::TAggregationRecordMemberAccessor::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 61–66

```
63 Объявляет — const int32 Index = static_cast<const FEntityEventAggregateRecordHandle&>(Node).GetRecordIndex();
64 Объявляет — const SEntityEventAggregationTableView::FEntityEventAggregationNode& AggregationRecord = EventAggregationRecords[Index];
65 Возвращает FTableCellValue(AggregationRecord.*Ptr)
```

<a id="sym-423460"></a>

## MassInsights::SEntityEventAggregationTableView::MakeAccessor

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 72 · function

```
auto MassInsights::SEntityEventAggregationTableView::MakeAccessor(MemberPtr Ptr)
```

AST · строки 72–75

```
74 Возвращает MakeShareable(new TAggregationRecordMemberAccessor<MemberPtr>(Ptr, EventAggregationRecords))
```

<a id="sym-423461"></a>

## MassInsights::SEntityEventAggregationTableRow::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 77 · function

```
void MassInsights::SEntityEventAggregationTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 77–85

```
79 Записывает в TablePtr значение InArgs._TablePtr
80 Записывает в RecordHandle значение InArgs._RowHandle
81 Записывает в AggregationTableView значение InArgs._ViewModel
82 Записывает в OnArchetypeSelected значение InArgs._OnArchetypeSelected
83 Вызывает SetEnabled(true)
84 Вызывает Super::Construct(Super::FArguments(), InOwnerTableView)
```

<a id="sym-423462"></a>

## MassInsights::SEntityEventAggregationTableRow::GenerateWidgetForColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 87 · function

```
TSharedRef<SWidget> MassInsights::SEntityEventAggregationTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 87–150

```
89 Объявляет — int32 Index = RecordHandle->GetRecordIndex();
90 Объявляет — TSharedPtr<SEntityEventAggregationTableView> VM = AggregationTableView.Pin();
91 Объявляет — const SEntityEventAggregationTableView::FEntityEventAggregationNode& AggregationRecord = VM->EventAggregationRecords[Index];
93 Объявляет — TSharedPtr<UE::Insights::FTableColumn> ColumnPtr = TablePtr->FindColumnChecked(InColumnName);
94 Если (!ColumnPtr.IsValid())
96   Возвращает SNew( STextBlock ) .Text(LOCTEXT("Unknown Column Message", "Unknown Column"))
100 Если (InColumnName == COLUMN_EntityID)
102   Возвращает SNew( STextBlock ) .Text(FText::Format(LOCTEXT("EntityID_Cell", "{0}"), AggregationRecord.EntityID ))
105 Иначе
105   Если (InColumnName == COLUMN_Archetype)
107     Возвращает SNew(SButton) .Text(LOCTEXT("Archetype", "Archetype")) .OnReleased(this, &SEntityEventAggregationTableRow::OnReleasedArchetypeButton, AggregationRecord.LastArchetype)
111   Иначе
111     Если (InColumnName == COLUMN_CreateTime)
113       Возвращает SNew( STextBlock ) .Text(ColumnPtr->GetValueAsText(*RecordHandle))
116     Иначе
116       Если (InColumnName == COLUMN_EventCount)
118         Возвращает SNew( STextBlock ) .Text(FText::Format(LOCTEXT("EventCount", "{0}"), AggregationRecord.Events ))
121       Иначе
121         Если (InColumnName == COLUMN_LastEventTime)
123           Возвращает SNew( STextBlock ) .Text(ColumnPtr->GetValueAsText(*RecordHandle))
126         Иначе
126           Если (InColumnName == COLUMN_Alive)
128             Если (AggregationRecord.bDestroyed)
130               Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(16.0, 16.0)) .ColorAndOpacity(FSlateColor(FColor(160.0f, 20.0f, 30.0f))) ]
140             Иначе
142               Возвращает SNullWidget::NullWidget
145           Иначе
147             Возвращает SNew( STextBlock ) .Text(LOCTEXT("Unknown Column", "Unknown Column"))
```

<a id="sym-423463"></a>

## MassInsights::SEntityEventAggregationTableRow::OnReleasedArchetypeButton

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 152 · function

```
void MassInsights::SEntityEventAggregationTableRow::OnReleasedArchetypeButton(uint64 ArchetypeID)
```

Передаёт управление OnArchetypeSelected.ExecuteIfBound с аргументами ArchetypeID. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает OnArchetypeSelected.ExecuteIfBound(ArchetypeID)
```

<a id="sym-423464"></a>

## MassInsights::SEntityEventAggregationTableView::SEntityEventAggregationTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 158 · function

```
MassInsights::SEntityEventAggregationTableView::SEntityEventAggregationTableView()
```

AST · строки 158–161

```
159 Инициализирует — : Table(MakeShared<UE::Insights::FTable>())
160 Пустое тело функции.
```

<a id="sym-423465"></a>

## MassInsights::SEntityEventAggregationTableView::~SEntityEventAggregationTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 163 · function

```
MassInsights::SEntityEventAggregationTableView::~SEntityEventAggregationTableView()
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-423466"></a>

## MassInsights::SEntityEventAggregationTableView::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 167 · function

```
void MassInsights::SEntityEventAggregationTableView::Construct(const FArguments & InArgs)
```

AST · строки 167–371

```
169 Записывает в OnArchetypeSelected значение InArgs._OnArchetypeSelected
170 Записывает в OnRowSelected значение InArgs._OnRowSelected
172 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ // TODO: This is a good place to add filtering tools SNullWidget::NullWidget ] +SVerticalBox::Slot() .VAlign(VAlign_Fill) .FillHeight(1.0f) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SAssignNew(TreeView, STreeView<TSharedPtr<FEntityEventAggregateRecordHandle>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&FilteredTreeViewRows) .OnGetChildren(this, &SEntityEventAggregationTableView::TreeView_OnGetChildren) .OnGenerateRow(this, &SEntityEventAggregationTableView::TreeView_OnGenerateRow) .OnSelectionChanged_Lambda([this](TSharedPtr<FEntityEventAggregateRecordHandle> Item, ESelectInfo::Type SelectInfo) { TArray<TSharedPtr<FEntityEventAggregateRecordHandle>> SelectedItems = TreeView->GetSelectedItems(); if (SelectedItems.Num() == 0) { FEntityEventSummaryRowSelectedParams Params { .IsSelected = false }; this->OnRowSelected.ExecuteIfBound(Params); } else if (EventAggregationRecords.IsValidIndex(SelectedItems[0]->GetRecordIndex())) { const FEntityEventAggregationNode& EventAggregationNode = EventAggregationRecords[SelectedItems[0]->GetRecordIndex()]; FEntityEventSummaryRowSelectedParams Params { .IsSelected = true, .EntityID = EventAggregationNode.EntityID, .FirstEventTime = EventAggregationNode.FirstEventTime, .LastEventTime = EventAggregationNode.LastEventTime, .TotalEvents = EventAggregationNode.Events }; this->OnRowSelected.ExecuteIfBound(Params); } }) .HeaderRow ( SAssignNew(HeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] ] // Status bar + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.05f, 0.1f, 0.2f, 1.0f)) .HAlign(HAlign_Center) [ SNew(STextBlock) .Margin(FMargin(4.0f, 1.0f, 4.0f, 1.0f)) .Text_Raw(this, &SEntityEventAggregationTableView::GetStatusBarText) .ColorAndOpacity(FLinearColor(1.0f, 0.75f, 0.5f, 1.0f)) .Visibility(EVisibility::Visible) ] ] ]
255 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
256 Объявляет — TSharedPtr<::Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager();
257 Если (InsightsManager.IsValid())
259   Вызывает InsightsManager->GetSessionChangedEvent().AddSP(this, &SEntityEventAggregationTableView::InsightsManager_OnSessionChanged)
260   Вызывает InsightsManager->GetSessionAnalysisCompletedEvent().AddSP(this, &SEntityEventAggregationTableView::InsightsManager_OnSessionAnalysisComplete)
263 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
264 Записывает в Session значение CurrentSession
266 Объявляет — TArray<TSharedRef<UE::Insights::FTableColumn>> Columns;
269 Объявляет — using namespace UE::Insights;
270 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(COLUMN_CreateTime);
271 Объявляет — FTableColumn& Column = *ColumnRef;
272 Вызывает Column.SetShortName(LOCTEXT("First Event Time", "First Event Time"))
273 Вызывает Column.SetTitleName(LOCTEXT("First Event Time", "First Event Time"))
274 Вызывает Column.SetDescription(LOCTEXT("First Event Time", "First Event Time"))
275 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
276 Вызывает Column.SetInitialWidth(100.0f)
277 Вызывает Column.SetMinWidth(42.0f)
278 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
279 Вызывает Column.SetDataType(ETableCellDataType::Double)
281 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeAccessor(&FEntityEventAggregationNode::FirstEventTime);
282 Вызывает Column.SetValueGetter(Getter)
284 Вызывает Column.SetValueFormatter(MakeShared<MassInsightsUI::FTableCellFormatterTimeHMS>())
286 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
287 Вызывает Column.SetValueSorter(Sorter)
289 Вызывает Columns.Add(ColumnRef)
293 Объявляет — using namespace UE::Insights;
294 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(COLUMN_EntityID);
295 Объявляет — FTableColumn& Column = *ColumnRef;
296 Вызывает Column.SetShortName(LOCTEXT("EntityID", "EntityID"))
297 Вызывает Column.SetTitleName(LOCTEXT("EntityID", "EntityID"))
298 Вызывает Column.SetDescription(LOCTEXT("EntityID", "EntityID"))
299 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
300 Вызывает Column.SetInitialWidth(100.0f)
301 Вызывает Column.SetMinWidth(42.0f)
302 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
303 Вызывает Column.SetDataType(ETableCellDataType::Custom)
305 Вызывает Columns.Add(ColumnRef)
309 Объявляет — using namespace UE::Insights;
310 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(COLUMN_EventCount);
311 Объявляет — FTableColumn& Column = *ColumnRef;
312 Вызывает Column.SetShortName(LOCTEXT("Total Events", "Total Events"))
313 Вызывает Column.SetTitleName(LOCTEXT("Total Events", "Total Events"))
314 Вызывает Column.SetDescription(LOCTEXT("Total Events", "Total Events"))
315 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
316 Вызывает Column.SetInitialWidth(80.0f)
317 Вызывает Column.SetMinWidth(41.0f)
318 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
319 Вызывает Column.SetDataType(ETableCellDataType::Int64)
321 Вызывает Columns.Add(ColumnRef)
325 Объявляет — using namespace UE::Insights;
326 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(COLUMN_Alive);
327 Объявляет — FTableColumn& Column = *ColumnRef;
328 Вызывает Column.SetShortName(LOCTEXT("Status", "Status"))
329 Вызывает Column.SetTitleName(LOCTEXT("Status", "Status"))
330 Вызывает Column.SetDescription(LOCTEXT("Status", "Status"))
331 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
332 Вызывает Column.SetInitialWidth(30.0f)
333 Вызывает Column.SetMinWidth(30.0f)
334 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
335 Вызывает Column.SetDataType(ETableCellDataType::Int64)
337 Вызывает Columns.Add(ColumnRef)
341 Объявляет — using namespace UE::Insights;
342 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(COLUMN_LastEventTime);
343 Объявляет — FTableColumn& Column = *ColumnRef;
344 Вызывает Column.SetShortName(LOCTEXT("Last Event Time", "Last Event Time"))
345 Вызывает Column.SetTitleName(LOCTEXT("Last Event Time", "Last Event Time"))
346 Вызывает Column.SetDescription(LOCTEXT("Last Event Time", "Last Event Time"))
347 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
348 Вызывает Column.SetInitialWidth(100.0f)
349 Вызывает Column.SetMinWidth(42.0f)
350 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
351 Вызывает Column.SetDataType(ETableCellDataType::Custom)
353 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeAccessor(&FEntityEventAggregationNode::LastEventTime);
354 Вызывает Column.SetValueGetter(Getter)
356 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<MassInsightsUI::FTableCellFormatterTimeHMS>();
357 Вызывает Column.SetValueFormatter(Formatter)
359 Вызывает Columns.Add(ColumnRef)
362 Вызывает Table->SetColumns(Columns)
364 Перебор — for (const TSharedRef<UE::Insights::FTableColumn>& ColumnRef : Table->GetColumns())
366   Если (ColumnRef->ShouldBeVisible())
368     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-423467"></a>

## MassInsights::SEntityEventAggregationTableView::Construct::__anon648be3f40102

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 201 · function

```
MassInsights::SEntityEventAggregationTableView::Construct::__anon648be3f40102(TSharedPtr<FEntityEventAggregateRecordHandle> Item, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 201–224

```
200 Захват лямбды — [this]
202 Объявляет — TArray<TSharedPtr<FEntityEventAggregateRecordHandle>> SelectedItems = TreeView->GetSelectedItems();
203 Если (SelectedItems.Num() == 0)
205   Объявляет — FEntityEventSummaryRowSelectedParams Params { .IsSelected = false };
209   Вызывает this->OnRowSelected.ExecuteIfBound(Params)
211 Иначе
211   Если (EventAggregationRecords.IsValidIndex(SelectedItems[0]->GetRecordIndex()))
213     Объявляет — const FEntityEventAggregationNode& EventAggregationNode = EventAggregationRecords[SelectedItems[0]->GetRecordIndex()];
214     Объявляет — FEntityEventSummaryRowSelectedParams Params { .IsSelected = true, .EntityID = EventAggregationNode.EntityID, .FirstEventTime = EventAggregationNode.FirstEventTime, .LastEventTime = EventAggregationNode.LastEventTime, .TotalEvents = EventAggregationNode.Events };
222     Вызывает this->OnRowSelected.ExecuteIfBound(Params)
```

<a id="sym-423468"></a>

## MassInsights::SEntityEventAggregationTableView::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 373 · function

```
void MassInsights::SEntityEventAggregationTableView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 373–388

```
375 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
377 Если (bRebuildTree)
379   Вызывает EntityToRecordIndexMap.Empty()
380   Записывает в EventsProcessed значение 0
381   Вызывает EventAggregationRecords.Empty()
382   Вызывает TreeView->RebuildList()
384   Записывает в bRebuildTree значение false
387 Вызывает IncrementalUpdate()
```

<a id="sym-423469"></a>

## MassInsights::SEntityEventAggregationTableView::InsightsManager_OnSessionChanged

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 390 · function

```
void MassInsights::SEntityEventAggregationTableView::InsightsManager_OnSessionChanged()
```

AST · строки 390–398

```
392 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
394 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
396 Записывает в Session значение CurrentSession
397 Вызывает Reset()
```

<a id="sym-423470"></a>

## MassInsights::SEntityEventAggregationTableView::InsightsManager_OnSessionAnalysisComplete

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 400 · function

```
void MassInsights::SEntityEventAggregationTableView::InsightsManager_OnSessionAnalysisComplete()
```

AST · строки 400–402

```
401 Пустое тело функции.
```

<a id="sym-423471"></a>

## MassInsights::SEntityEventAggregationTableView::TreeView_OnGenerateRow

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 404 · function

```
TSharedRef<ITableRow> MassInsights::SEntityEventAggregationTableView::TreeView_OnGenerateRow(TSharedPtr<FEntityEventAggregateRecordHandle> RowHandle,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 404–420

```
407 Объявляет — TSharedPtr<SWidget> SharedThisAsWidget = AsShared();
408 Объявляет — auto SharedThis = StaticCastSharedPtr<SEntityEventAggregationTableView>(SharedThisAsWidget);
409 Объявляет — TSharedRef<ITableRow> TableRow = SNew(MassInsights::SEntityEventAggregationTableRow, OwnerTable) .TablePtr(Table) .RowHandle(RowHandle) .ViewModel(SharedThis) .OnArchetypeSelected_Lambda([this](uint64 ArchetypeID) { OnArchetypeSelected.ExecuteIfBound(ArchetypeID); });
419 Возвращает TableRow
```

<a id="sym-423472"></a>

## MassInsights::SEntityEventAggregationTableView::TreeView_OnGenerateRow::__anon648be3f40202

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 415 · function

```
MassInsights::SEntityEventAggregationTableView::TreeView_OnGenerateRow::__anon648be3f40202(uint64 ArchetypeID)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [this]
416 Вызывает OnArchetypeSelected.ExecuteIfBound(ArchetypeID)
```

<a id="sym-423473"></a>

## MassInsights::SEntityEventAggregationTableView::TreeView_OnGetChildren

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 422 · function

```
void MassInsights::SEntityEventAggregationTableView::TreeView_OnGetChildren(TSharedPtr<FEntityEventAggregateRecordHandle> InParent,TArray<TSharedPtr<FEntityEventAggregateRecordHandle>> & OutChildren)
```

AST · строки 422–426

```
425 Завершает вызов без значения
```

<a id="sym-423474"></a>

## MassInsights::SEntityEventAggregationTableView::Reset

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 428 · function

```
void MassInsights::SEntityEventAggregationTableView::Reset()
```

Выполняет присваивание bRebuildTree из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–431

```
430 Записывает в bRebuildTree значение true
```

<a id="sym-423475"></a>

## MassInsights::SEntityEventAggregationTableView::IncrementalUpdate

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 433 · function

```
void MassInsights::SEntityEventAggregationTableView::IncrementalUpdate()
```

AST · строки 433–547

```
435 Объявляет — using namespace UE::Mass::Trace;
437 Если (Session.IsValid())
439   Объявляет — uint64 PostUpdate_NextIncrementalEventIndex = EventsProcessed;
441   Объявляет — const int32 PreUpdateRecordCount = EventAggregationRecords.Num();
444   Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*Session);
446   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider);
448   Объявляет — constexpr uint64 MaximumEventsToCheck = 100000;
450   Записывает в EstimatedEventCount значение Provider.GetEntityEventCount()
452   Вызывает Provider.EnumerateEntityEvents( EventsProcessed, MaximumEventsToCheck, [this, &PostUpdate_NextIncrementalEventIndex](const FEntityEventRecord& Event, uint64 EventIndex) { ++PostUpdate_NextIncrementalEventIndex; switch (Event.Operation) { case EEntityEventType::Created: { const int32 RecordIndex = EventAggregationRecords.Num(); EntityToRecordIndexMap.Add(Event.Entity, EventAggregationRecords.Num()); EventAggregationRecords.Emplace(FEntityEventAggregationNode { .EntityID = Event.Entity, .LastArchetype = Event.ArchetypeID, .Events = 1, .bDestroyed = false, .FirstEventTime = Event.Time, .LastEventTime = Event.Time, .RowHandle = MakeShared<FEntityEventAggregateRecordHandle>(RecordIndex) }); } break; case EEntityEventType::ArchetypeChange: { int32* IndexPtr = EntityToRecordIndexMap.Find(Event.Entity); if (IndexPtr != nullptr) { // Update the row, maintain the creation time FEntityEventAggregationNode& RecordIndex = EventAggregationRecords[*IndexPtr]; RecordIndex.LastArchetype = Event.ArchetypeID; RecordIndex.Events++; RecordIndex.LastEventTime = Event.Time; } else { const int32 RecordIndex = EventAggregationRecords.Num(); EntityToRecordIndexMap.Add(Event.Entity, EventAggregationRecords.Num()); EventAggregationRecords.Emplace(FEntityEventAggregationNode { .EntityID = Event.Entity, .LastArchetype = Event.ArchetypeID, .Events = 1, .bDestroyed = false, .FirstEventTime = Event.Time, .LastEventTime = Event.Time, .RowHandle = MakeShared<FEntityEventAggregateRecordHandle>(RecordIndex) }); } } break; case EEntityEventType::Destroyed: { int32* IndexPtr = EntityToRecordIndexMap.Find(Event.Entity); if (IndexPtr != nullptr) { FEntityEventAggregationNode& Record = EventAggregationRecords[*IndexPtr]; Record.Events++; Record.bDestroyed = true; Record.LastEventTime = Event.Time; } else { const int32 RecordIndex = EventAggregationRecords.Num(); EntityToRecordIndexMap.Add(Event.Entity, EventAggregationRecords.Num()); EventAggregationRecords.Emplace(FEntityEventAggregationNode { .EntityID = Event.Entity, .LastArchetype = Event.ArchetypeID, .Events = 1, .bDestroyed = true, .FirstEventTime = Event.Time, .LastEventTime = Event.Time, .RowHandle = MakeShared<FEntityEventAggregateRecordHandle>(RecordIndex) }); } } break; } })
536   Если (EventsProcessed != PostUpdate_NextIncrementalEventIndex)
538     Цикл — for (int32 RecordIndex = PreUpdateRecordCount; RecordIndex < EventAggregationRecords.Num(); RecordIndex++)
540       Вызывает FilteredTreeViewRows.Add(EventAggregationRecords[RecordIndex].RowHandle)
543     Вызывает TreeView->RequestListRefresh()
545   Записывает в EventsProcessed значение PostUpdate_NextIncrementalEventIndex
546 Операция — ;
```

<a id="sym-423476"></a>

## MassInsights::SEntityEventAggregationTableView::IncrementalUpdate::__anon648be3f40302

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 456 · function

```
MassInsights::SEntityEventAggregationTableView::IncrementalUpdate::__anon648be3f40302(const FEntityEventRecord& Event, uint64 EventIndex)
```

Лямбда AST · строки 456–533

```
455 Захват лямбды — [this, &PostUpdate_NextIncrementalEventIndex]
457 Операция — ++PostUpdate_NextIncrementalEventIndex
459 Выбор ветви — switch (Event.Operation)
461   Ветка EEntityEventType::Created
463     Объявляет — const int32 RecordIndex = EventAggregationRecords.Num();
464     Вызывает EntityToRecordIndexMap.Add(Event.Entity, EventAggregationRecords.Num())
465     Вызывает EventAggregationRecords.Emplace(FEntityEventAggregationNode { .EntityID = Event.Entity, .LastArchetype = Event.ArchetypeID, .Events = 1, .bDestroyed = false, .FirstEventTime = Event.Time, .LastEventTime = Event.Time, .RowHandle = MakeShared<FEntityEventAggregateRecordHandle>(RecordIndex) })
476     Выходит из ближайшего цикла или switch — break;
477   Ветка EEntityEventType::ArchetypeChange
479     Объявляет — int32* IndexPtr = EntityToRecordIndexMap.Find(Event.Entity);
480     Если (IndexPtr != nullptr)
483       Объявляет — FEntityEventAggregationNode& RecordIndex = EventAggregationRecords[*IndexPtr];
484       Записывает в RecordIndex.LastArchetype значение Event.ArchetypeID
485       Операция — RecordIndex.Events++
486       Записывает в RecordIndex.LastEventTime значение Event.Time
488     Иначе
490       Объявляет — const int32 RecordIndex = EventAggregationRecords.Num();
491       Вызывает EntityToRecordIndexMap.Add(Event.Entity, EventAggregationRecords.Num())
492       Вызывает EventAggregationRecords.Emplace(FEntityEventAggregationNode { .EntityID = Event.Entity, .LastArchetype = Event.ArchetypeID, .Events = 1, .bDestroyed = false, .FirstEventTime = Event.Time, .LastEventTime = Event.Time, .RowHandle = MakeShared<FEntityEventAggregateRecordHandle>(RecordIndex) })
504     Выходит из ближайшего цикла или switch — break;
505   Ветка EEntityEventType::Destroyed
507     Объявляет — int32* IndexPtr = EntityToRecordIndexMap.Find(Event.Entity);
508     Если (IndexPtr != nullptr)
510       Объявляет — FEntityEventAggregationNode& Record = EventAggregationRecords[*IndexPtr];
511       Операция — Record.Events++
512       Записывает в Record.bDestroyed значение true
513       Записывает в Record.LastEventTime значение Event.Time
515     Иначе
517       Объявляет — const int32 RecordIndex = EventAggregationRecords.Num();
518       Вызывает EntityToRecordIndexMap.Add(Event.Entity, EventAggregationRecords.Num())
519       Вызывает EventAggregationRecords.Emplace(FEntityEventAggregationNode { .EntityID = Event.Entity, .LastArchetype = Event.ArchetypeID, .Events = 1, .bDestroyed = true, .FirstEventTime = Event.Time, .LastEventTime = Event.Time, .RowHandle = MakeShared<FEntityEventAggregateRecordHandle>(RecordIndex) })
531     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-423477"></a>

## MassInsights::SEntityEventAggregationTableView::ShowColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 549 · function

```
void MassInsights::SEntityEventAggregationTableView::ShowColumn(const FName ColumnId)
```

AST · строки 549–590

```
551 Объявляет — UE::Insights::FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
552 Вызывает Column.Show()
554 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
555 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .FillWidth(Column.GetInitialWidth()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SEntityEventAggregationTableView::GetColumnHeaderText, Column.GetId()) ] ]
576 Объявляет — int32 ColumnIndex = 0;
577 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
578 Объявляет — const int32 NumColumns = HeaderRow->GetColumns().Num();
579 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
581   Объявляет — const SHeaderRow::FColumn& CurrentColumn = HeaderRow->GetColumns()[ColumnIndex];
582   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
583   Если (NewColumnPosition < CurrentColumnPosition)
585     Выходит из ближайшего цикла или switch — break;
589 Вызывает HeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-423478"></a>

## MassInsights::SEntityEventAggregationTableView::GetColumnHeaderText

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 592 · function

```
FText MassInsights::SEntityEventAggregationTableView::GetColumnHeaderText(const FName ColumnId) const
```

AST · строки 592–596

```
594 Объявляет — const UE::Insights::FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
595 Возвращает Column.GetShortName()
```

<a id="sym-423479"></a>

## MassInsights::SEntityEventAggregationTableView::GetStatusBarText

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.cpp, строка 598 · function

```
FText MassInsights::SEntityEventAggregationTableView::GetStatusBarText() const
```

AST · строки 598–601

```
600 Возвращает FText::Format(LOCTEXT("EntityStatusBarText", "-- Entities:{0} Events:{1}/{2}--"), FilteredTreeViewRows.Num(), EventsProcessed, EstimatedEventCount)
```

<a id="sym-423480"></a>

## MassInsights::FEntityEventAggregateRecordHandle::INSIGHTS_DECLARE_RTTI

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 23 · prototype

```
MassInsights::FEntityEventAggregateRecordHandle::INSIGHTS_DECLARE_RTTI(FEntityEventAggregateRecordHandle,UE::Insights::FBaseTreeNode)
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-423481"></a>

## MassInsights::FEntityEventAggregateRecordHandle::FEntityEventAggregateRecordHandle

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 26 · prototype

```
MassInsights::FEntityEventAggregateRecordHandle::FEntityEventAggregateRecordHandle(int32 InRecordIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-423482"></a>

## MassInsights::FEntityEventAggregateRecordHandle::GetDisplayName

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 28 · prototype

```
const FText MassInsights::FEntityEventAggregateRecordHandle::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423456)

<a id="sym-423483"></a>

## MassInsights::FEntityEventAggregateRecordHandle::GetRecordIndex

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 29 · prototype

```
int32 MassInsights::FEntityEventAggregateRecordHandle::GetRecordIndex() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423457)

<a id="sym-423484"></a>

## MassInsights::SEntityEventAggregationTableRow::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 42 · function

```
MassInsights::SEntityEventAggregationTableRow::SLATE_BEGIN_ARGS(SEntityEventAggregationTableRow)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-423485"></a>

## MassInsights::SEntityEventAggregationTableRow::SLATE_ARGUMENT

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 43 · prototype

```
MassInsights::SEntityEventAggregationTableRow::SLATE_ARGUMENT(TSharedPtr<UE::Insights::FTable>,TablePtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-423486"></a>

## MassInsights::SEntityEventAggregationTableRow::GenerateWidgetForColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 51 · prototype

```
TSharedRef<SWidget> MassInsights::SEntityEventAggregationTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423462)

<a id="sym-423487"></a>

## MassInsights::SEntityEventAggregationTableRow::OnReleasedArchetypeButton

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 54 · prototype

```
void MassInsights::SEntityEventAggregationTableRow::OnReleasedArchetypeButton(uint64 ArchetypeID)
```

[Разбор связанной реализации](symbols-0424.md#sym-423463)

<a id="sym-423488"></a>

## MassInsights::DECLARE_DELEGATE_OneParam

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 73 · prototype

```
MassInsights::DECLARE_DELEGATE_OneParam(FEntityEventContainerRowSelected,const FEntityEventSummaryRowSelectedParams &)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FEntityEventContainerRowSelected,const FEntityEventSummaryRowSelectedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-423489"></a>

## MassInsights::SEntityEventAggregationTableView::SEntityEventAggregationTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 79 · prototype

```
MassInsights::SEntityEventAggregationTableView::SEntityEventAggregationTableView()
```

[Разбор связанной реализации](symbols-0424.md#sym-423464)

<a id="sym-423490"></a>

## MassInsights::SEntityEventAggregationTableView::~SEntityEventAggregationTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 80 · prototype

```
MassInsights::SEntityEventAggregationTableView::~SEntityEventAggregationTableView()
```

[Разбор связанной реализации](symbols-0424.md#sym-423465)

<a id="sym-423491"></a>

## MassInsights::SEntityEventAggregationTableView::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 82 · function

```
MassInsights::SEntityEventAggregationTableView::SLATE_BEGIN_ARGS(SEntityEventAggregationTableView)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-423492"></a>

## MassInsights::SEntityEventAggregationTableView::SLATE_EVENT

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 83 · prototype

```
MassInsights::SEntityEventAggregationTableView::SLATE_EVENT(MassInsightsUI::FOnSelectedArchetype,OnArchetypeSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-423493"></a>

## MassInsights::SEntityEventAggregationTableView::Reset

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 88 · prototype

```
void MassInsights::SEntityEventAggregationTableView::Reset()
```

[Разбор связанной реализации](symbols-0424.md#sym-423474)

<a id="sym-423494"></a>

## MassInsights::SEntityEventAggregationTableView::InsightsManager_OnSessionChanged

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 90 · prototype

```
void MassInsights::SEntityEventAggregationTableView::InsightsManager_OnSessionChanged()
```

[Разбор связанной реализации](symbols-0424.md#sym-423469)

<a id="sym-423495"></a>

## MassInsights::SEntityEventAggregationTableView::InsightsManager_OnSessionAnalysisComplete

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 91 · prototype

```
void MassInsights::SEntityEventAggregationTableView::InsightsManager_OnSessionAnalysisComplete()
```

[Разбор связанной реализации](symbols-0424.md#sym-423470)

<a id="sym-423496"></a>

## MassInsights::SEntityEventAggregationTableView::TreeView_OnGenerateRow

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 93 · prototype

```
TSharedRef<ITableRow> MassInsights::SEntityEventAggregationTableView::TreeView_OnGenerateRow(TSharedPtr<FEntityEventAggregateRecordHandle> NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0424.md#sym-423471)

<a id="sym-423497"></a>

## MassInsights::SEntityEventAggregationTableView::TreeView_OnGetChildren

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 94 · prototype

```
void MassInsights::SEntityEventAggregationTableView::TreeView_OnGetChildren(TSharedPtr<FEntityEventAggregateRecordHandle> InParent,TArray<TSharedPtr<FEntityEventAggregateRecordHandle>> & OutChildren)
```

[Разбор связанной реализации](symbols-0424.md#sym-423473)

<a id="sym-423498"></a>

## MassInsights::SEntityEventAggregationTableView::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 96 · prototype

```
void MassInsights::SEntityEventAggregationTableView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0424.md#sym-423468)

<a id="sym-423499"></a>

## MassInsights::SEntityEventAggregationTableView::IncrementalUpdate

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 98 · prototype

```
void MassInsights::SEntityEventAggregationTableView::IncrementalUpdate()
```

[Разбор связанной реализации](symbols-0424.md#sym-423475)

<a id="sym-423500"></a>

## MassInsights::SEntityEventAggregationTableView::ShowColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 99 · prototype

```
void MassInsights::SEntityEventAggregationTableView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0424.md#sym-423477)

<a id="sym-423501"></a>

## MassInsights::SEntityEventAggregationTableView::GetColumnHeaderText

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 100 · prototype

```
FText MassInsights::SEntityEventAggregationTableView::GetColumnHeaderText(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423478)

<a id="sym-423502"></a>

## MassInsights::SEntityEventAggregationTableView::GetStatusBarText

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 102 · prototype

```
FText MassInsights::SEntityEventAggregationTableView::GetStatusBarText() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423479)

<a id="sym-423503"></a>

## MassInsights::SEntityEventAggregationTableView::MakeAccessor

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventAggregationTableView.h, строка 129 · prototype

```
auto MassInsights::SEntityEventAggregationTableView::MakeAccessor(MemberPtr Ptr)
```

[Разбор связанной реализации](symbols-0424.md#sym-423460)

<a id="sym-423504"></a>

## MassInsightsUI::SEntityEventsTableRow::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 32 · function

```
MassInsightsUI::SEntityEventsTableRow::SLATE_BEGIN_ARGS(SEntityEventsTableRow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-423505"></a>

## MassInsightsUI::SEntityEventsTableRow::SLATE_ARGUMENT

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 33 · prototype

```
MassInsightsUI::SEntityEventsTableRow::SLATE_ARGUMENT(TSharedPtr<UE::Insights::FTable>,TablePtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-423506"></a>

## MassInsightsUI::SEntityEventsTableRow::GenerateWidgetForColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 42 · prototype

```
TSharedRef<SWidget> MassInsightsUI::SEntityEventsTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423509)

<a id="sym-423507"></a>

## MassInsightsUI::SEntityEventsTableRow::OnReleasedArchetypeButton

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 45 · prototype

```
void MassInsightsUI::SEntityEventsTableRow::OnReleasedArchetypeButton(uint64 ArchetypeID)
```

[Разбор связанной реализации](symbols-0424.md#sym-423512)

<a id="sym-423508"></a>

## MassInsightsUI::SEntityEventsTableRow::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 54 · function

```
void MassInsightsUI::SEntityEventsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 54–67

```
56 Записывает в TablePtr значение InArgs._TablePtr
57 Записывает в EventNode значение InArgs._EventNode
58 Записывает в ViewModel значение InArgs._ViewModel
59 Записывает в AnalysisSession значение InArgs._AnalysisSession
60 Вызывает check(TablePtr)
61 Вызывает check(EventNode)
62 Вызывает check(ViewModel.IsValid())
63 Вызывает check(AnalysisSession)
64 Записывает в OnArchetypeSelected значение InArgs._OnArchetypeSelected
65 Вызывает SetEnabled(true)
66 Вызывает Super::Construct(Super::FArguments(), InOwnerTableView)
```

<a id="sym-423509"></a>

## MassInsightsUI::SEntityEventsTableRow::GenerateWidgetForColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 69 · function

```
TSharedRef<SWidget> MassInsightsUI::SEntityEventsTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 69–138

```
71 Объявляет — using namespace UE::Mass::Trace;
73 Объявляет — const uint64 ProviderEventIndex = EventNode->GetProviderEventIndex();
74 Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*AnalysisSession);
76 Объявляет — TValueOrError<FEntityEventRecord, void> Event = MakeError();
78 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider);
80 Записывает в Event значение Provider.GetEntityEvent(ProviderEventIndex)
82 Если (!Event.HasValue())
84   Возвращает SNew(STextBlock).Text(LOCTEXT("MissingEventIndex", "N/A'"))
87 Объявляет — TSharedPtr<UE::Insights::FTableColumn> ColumnPtr = TablePtr->FindColumnChecked(InColumnName);
89 Если (InColumnName == COLUMN_EventTime)
91   Объявляет — TOptional<UE::Insights::FTableCellValue> ValueThing = ColumnPtr->GetValue(*EventNode);
92   Возвращает SNew( STextBlock ) .Text(ColumnPtr->GetValueAsText(*EventNode))
95 Иначе
95   Если (InColumnName == COLUMN_Operation)
97     Объявляет — const FSlateBrush* Icon = [EventType = Event.GetValue().Operation] { switch (EventType) { case EEntityEventType::Created: return FAppStyle::GetBrush("Icons.Plus"); case EEntityEventType::ArchetypeChange: return FAppStyle::GetBrush("Icons.ArrowRight"); case EEntityEventType::Destroyed: return FAppStyle::GetBrush("Icons.X"); default: return FAppStyle::GetBrush("Icons.Warning"); } }();
112     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SImage) .Image(Icon) .DesiredSizeOverride(FVector2D(16.0, 16.0)) .ColorAndOpacity([EventType = Event.GetValue().Operation]() { switch (EventType) { case EEntityEventType::Created: return FSlateColor(FColor(30.0f, 200.0f, 20.0f)); case EEntityEventType::ArchetypeChange: return FSlateColor(FColor(200.0f, 200.0f, 200.0f)); case EEntityEventType::Destroyed: return FSlateColor(FColor(160.0f, 20.0f, 30.0f)); default: return FSlateColor(FColor(255,255,255)); } }()) ]
136 Возвращает SNew( STextBlock ) .Text(LOCTEXT("Unknown Column", "Unknown Column"))
```

<a id="sym-423510"></a>

## MassInsightsUI::SEntityEventsTableRow::GenerateWidgetForColumn::__anona76603bf0102

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 98 · function

```
MassInsightsUI::SEntityEventsTableRow::GenerateWidgetForColumn::__anona76603bf0102
```

Лямбда AST · строки 98–110

```
97 Захват лямбды — [EventType = Event.GetValue().Operation]
99 Выбор ветви — switch (EventType)
101   Ветка EEntityEventType::Created
102     Возвращает FAppStyle::GetBrush("Icons.Plus")
103   Ветка EEntityEventType::ArchetypeChange
104     Возвращает FAppStyle::GetBrush("Icons.ArrowRight")
105   Ветка EEntityEventType::Destroyed
106     Возвращает FAppStyle::GetBrush("Icons.X")
107   Ветка default
108     Возвращает FAppStyle::GetBrush("Icons.Warning")
```

<a id="sym-423511"></a>

## MassInsightsUI::SEntityEventsTableRow::GenerateWidgetForColumn::__anona76603bf0202

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 120 · function

```
MassInsightsUI::SEntityEventsTableRow::GenerateWidgetForColumn::__anona76603bf0202()
```

Лямбда AST · строки 120–132

```
119 Захват лямбды — [EventType = Event.GetValue().Operation]
121 Выбор ветви — switch (EventType)
123   Ветка EEntityEventType::Created
124     Возвращает FSlateColor(FColor(30.0f, 200.0f, 20.0f))
125   Ветка EEntityEventType::ArchetypeChange
126     Возвращает FSlateColor(FColor(200.0f, 200.0f, 200.0f))
127   Ветка EEntityEventType::Destroyed
128     Возвращает FSlateColor(FColor(160.0f, 20.0f, 30.0f))
129   Ветка default
130     Возвращает FSlateColor(FColor(255,255,255))
```

<a id="sym-423512"></a>

## MassInsightsUI::SEntityEventsTableRow::OnReleasedArchetypeButton

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 140 · function

```
void MassInsightsUI::SEntityEventsTableRow::OnReleasedArchetypeButton(uint64 ArchetypeID)
```

Передаёт управление OnArchetypeSelected.ExecuteIfBound с аргументами ArchetypeID. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает OnArchetypeSelected.ExecuteIfBound(ArchetypeID)
```

<a id="sym-423513"></a>

## MassInsightsUI::SEntityEventsTableView::FEventNode::FEventNode

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 145 · function

```
MassInsightsUI::SEntityEventsTableView::FEventNode::FEventNode(uint64 InProviderEntityIndex)
```

Границы Ctags · строки 145–149

```
148 Пустое тело функции.
```

<a id="sym-423514"></a>

## MassInsightsUI::SEntityEventsTableView::FEventNode::GetDisplayName

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 151 · function

```
const FText MassInsightsUI::SEntityEventsTableView::FEventNode::GetDisplayName() const
```

Границы Ctags · строки 151–154

```
153 Возвращает FText::FromString(FString::Printf(TEXT("event_%llu"), ProviderEntityIndex))
```

<a id="sym-423515"></a>

## MassInsightsUI::INSIGHTS_IMPLEMENT_RTTI

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 156 · prototype

```
MassInsightsUI::INSIGHTS_IMPLEMENT_RTTI(SEntityEventsTableView::FEventNode)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-423516"></a>

## MassInsightsUI::SEntityEventsTableView::FEventNode::GetProviderEventIndex

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 158 · function

```
uint64 MassInsightsUI::SEntityEventsTableView::FEventNode::GetProviderEventIndex() const
```

Границы Ctags · строки 158–161

```
160 Возвращает ProviderEntityIndex
```

<a id="sym-423517"></a>

## MassInsightsUI::SEntityEventsTableView::SEntityEventsTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 163 · function

```
MassInsightsUI::SEntityEventsTableView::SEntityEventsTableView()
```

AST · строки 163–166

```
164 Инициализирует — : Table(MakeShared<UE::Insights::FTable>())
165 Пустое тело функции.
```

<a id="sym-423518"></a>

## MassInsightsUI::SEntityEventsTableView::TreeView_OnSelectionChanged

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 168 · function

```
void MassInsightsUI::SEntityEventsTableView::TreeView_OnSelectionChanged(TSharedPtr<FEventNode> EventNode,ESelectInfo::Type Arg) const
```

AST · строки 168–177

```
170 Если (EventNode)
172   Объявляет — FOnSelectedEntityEventParams Params;
173   Записывает в Params.ProviderEventIndex значение EventNode->GetProviderEventIndex()
175   Вызывает OnEntityEventSelected.ExecuteIfBound(Params)
```

<a id="sym-423519"></a>

## MassInsightsUI::SEntityEventsTableView::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 179 · function

```
void MassInsightsUI::SEntityEventsTableView::Construct(const FArguments & InArgs)
```

AST · строки 179–311

```
181 Объявляет — using namespace UE::Mass::Trace;
183 Записывает в OnEntityEventSelected значение InArgs._OnEntityEventSelected
184 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ // TODO Filtering stuff here SNullWidget::NullWidget ] +SVerticalBox::Slot() .VAlign(VAlign_Fill) .FillHeight(1.0f) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SAssignNew(TreeView, STreeView<TSharedPtr<FEventNode>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&FilteredSortedEvents) .OnGetChildren(this, &SEntityEventsTableView::TreeView_OnGetChildren) .OnGenerateRow(this, &SEntityEventsTableView::TreeView_OnGenerateRow) .OnSelectionChanged(this, &SEntityEventsTableView::TreeView_OnSelectionChanged) .HeaderRow ( SAssignNew(HeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] ] ]
223 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
224 Объявляет — TSharedPtr<Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager();
225 Если (InsightsManager.IsValid())
227   Вызывает InsightsManager->GetSessionChangedEvent().AddSP(this, &SEntityEventsTableView::InsightsManager_OnSessionChanged)
230 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
231 Записывает в Session значение CurrentSession
233 Объявляет — TArray<TSharedRef<UE::Insights::FTableColumn>> Columns;
236 Объявляет — using namespace UE::Insights;
237 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(COLUMN_EventTime);
238 Объявляет — FTableColumn& Column = *ColumnRef;
239 Вызывает Column.SetShortName(LOCTEXT("Event Time", "Event Time"))
240 Вызывает Column.SetTitleName(LOCTEXT("Event Time", "Event Time"))
241 Вызывает Column.SetDescription(LOCTEXT("Event Time", "Event Time"))
242 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
243 Вызывает Column.SetInitialWidth(206.0f)
244 Вызывает Column.SetMinWidth(42.0f)
245 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
246 Вызывает Column.SetDataType(ETableCellDataType::Double)
248 Операция — class FEventTimeGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { const FEventNode& EventNode = static_cast<const FEventNode&>(Node); const uint64 ProviderEventIndex = EventNode.GetProviderEventIndex(); IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"); TSharedPtr<Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager(); if (InsightsManager.IsValid()) { TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession(); if (CurrentSession.IsValid()) { const IMassTraceProvider& Provider = ReadMassTraceProvider(*CurrentSession); { TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider); TValueOrError<FEntityEventRecord, void> EventData = Provider.GetEntityEvent(ProviderEventIndex); if (EventData.HasValue()) { return FTableCellValue(EventData.GetValue().Time); } } } } return TOptional<FTableCellValue>(); } }
279 Вызывает Column.SetValueGetter(MakeShared<FEventTimeGetter>())
281 Вызывает Column.SetValueFormatter(MakeShared<FTableCellFormatterTimeHMS>())
283 Вызывает Columns.Add(ColumnRef)
287 Объявляет — using namespace UE::Insights;
288 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(COLUMN_Operation);
289 Объявляет — FTableColumn& Column = *ColumnRef;
290 Вызывает Column.SetShortName(LOCTEXT("Operation", "Operation"))
291 Вызывает Column.SetTitleName(LOCTEXT("Operation", "Operation"))
292 Вызывает Column.SetDescription(LOCTEXT("Operation", "Operation"))
293 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
294 Вызывает Column.SetInitialWidth(206.0f)
295 Вызывает Column.SetMinWidth(42.0f)
296 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
297 Вызывает Column.SetDataType(ETableCellDataType::Int64)
299 Вызывает Columns.Add(ColumnRef)
302 Вызывает Table->SetColumns(Columns)
304 Перебор — for (const TSharedRef<UE::Insights::FTableColumn>& ColumnRef : Table->GetColumns())
306   Если (ColumnRef->ShouldBeVisible())
308     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-423520"></a>

## MassInsightsUI::SEntityEventsTableView::Construct::FEventTimeGetter::GetValue

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 251 · function

```
const TOptional<FTableCellValue> MassInsightsUI::SEntityEventsTableView::Construct::FEventTimeGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 251–276

```
253 Объявляет — const FEventNode& EventNode = static_cast<const FEventNode&>(Node);
254 Объявляет — const uint64 ProviderEventIndex = EventNode.GetProviderEventIndex();
256 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
257 Объявляет — TSharedPtr<Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager();
258 Если (InsightsManager.IsValid())
260   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
261   Если (CurrentSession.IsValid())
263     Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*CurrentSession);
266     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider);
267     Объявляет — TValueOrError<FEntityEventRecord, void> EventData = Provider.GetEntityEvent(ProviderEventIndex);
268     Если (EventData.HasValue())
270       Возвращает FTableCellValue(EventData.GetValue().Time)
275 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-423521"></a>

## MassInsightsUI::SEntityEventsTableView::SetEntities

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 313 · function

```
void MassInsightsUI::SEntityEventsTableView::SetEntities(TConstArrayView<uint64> InEntities)
```

AST · строки 313–317

```
315 Записывает в Entities значение InEntities
316 Записывает в bRebuildTable значение true
```

<a id="sym-423522"></a>

## MassInsightsUI::SEntityEventsTableView::TreeView_OnGenerateRow

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 319 · function

```
TSharedRef<ITableRow> MassInsightsUI::SEntityEventsTableView::TreeView_OnGenerateRow(TSharedPtr<FEventNode> InEventNode,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 319–337

```
323 Объявляет — TSharedPtr<SWidget> SharedThisAsWidget = AsShared();
324 Объявляет — auto SharedThis = StaticCastSharedPtr<SEntityEventsTableView>(SharedThisAsWidget);
325 Объявляет — TSharedRef<ITableRow> TableRow = SNew(MassInsightsUI::SEntityEventsTableRow, OwnerTable) .TablePtr(Table) .EventNode(InEventNode) .ViewModel(SharedThis) .AnalysisSession(Session) .OnArchetypeSelected_Lambda([this](uint64 ArchetypeID) { OnArchetypeSelected.ExecuteIfBound(ArchetypeID); });
336 Возвращает TableRow
```

<a id="sym-423523"></a>

## MassInsightsUI::SEntityEventsTableView::TreeView_OnGenerateRow::__anona76603bf0302

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 332 · function

```
MassInsightsUI::SEntityEventsTableView::TreeView_OnGenerateRow::__anona76603bf0302(uint64 ArchetypeID)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [this]
333 Вызывает OnArchetypeSelected.ExecuteIfBound(ArchetypeID)
```

<a id="sym-423524"></a>

## MassInsightsUI::SEntityEventsTableView::TreeView_OnGetChildren

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 339 · function

```
void MassInsightsUI::SEntityEventsTableView::TreeView_OnGetChildren(TSharedPtr<FEventNode> InParent,TArray<TSharedPtr<FEventNode>> & OutChildren)
```

AST · строки 339–341

```
340 Пустое тело функции.
```

<a id="sym-423525"></a>

## MassInsightsUI::SEntityEventsTableView::IncrementalUpdate

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 343 · function

```
void MassInsightsUI::SEntityEventsTableView::IncrementalUpdate()
```

AST · строки 343–395

```
345 Объявляет — using namespace UE::Mass::Trace;
347 Если (Session.IsValid())
349   Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*Session);
353   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider);
355   Объявляет — constexpr uint64 MaximumEventsToProcess = 10000;
357   Объявляет — const int32 PreviousEventNodeCount = Events.Num();
359   Объявляет — uint64 NewNextEventIndex = NextEventIndex;
360   Вызывает Provider.EnumerateEntityEvents(NextEventIndex, MaximumEventsToProcess, [this, &NewNextEventIndex](const FEntityEventRecord& Event, uint64 ProviderEventIndex) { ++NewNextEventIndex; const uint64* EntityPtr = Algo::Find(Entities, Event.Entity); if (!EntityPtr) { return; } const int32 EntityIndex = static_cast<int32>(static_cast<uint64>((EntityPtr - Entities.GetData())) / sizeof(uint64)); check(EntityIndex >= 0 && EntityIndex < Entities.Num()); TSharedPtr<FEventNode> EventNode = MakeShared<FEventNode>(ProviderEventIndex); Events.Emplace(MoveTemp(EventNode)); })
377   Объявляет — const int32 NewEventNodesAdded = Events.Num() - PreviousEventNodeCount;
379   Если (NewEventNodesAdded > 0)
382     Вызывает FilteredSortedEvents.Reserve(Events.Num())
383     Цикл — for (int32 Index = PreviousEventNodeCount; Index < Events.Num(); Index++)
385       Вызывает FilteredSortedEvents.Add(Events[Index])
388     Вызывает TreeView->RebuildList()
391   Записывает в NextEventIndex значение NewNextEventIndex
```

<a id="sym-423526"></a>

## MassInsightsUI::SEntityEventsTableView::IncrementalUpdate::__anona76603bf0402

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 361 · function

```
MassInsightsUI::SEntityEventsTableView::IncrementalUpdate::__anona76603bf0402(const FEntityEventRecord& Event, uint64 ProviderEventIndex)
```

Лямбда AST · строки 361–375

```
360 Захват лямбды — [this, &NewNextEventIndex]
362 Операция — ++NewNextEventIndex
364 Объявляет — const uint64* EntityPtr = Algo::Find(Entities, Event.Entity);
365 Если (!EntityPtr)
367   Завершает вызов без значения
370 Объявляет — const int32 EntityIndex = static_cast<int32>(static_cast<uint64>((EntityPtr - Entities.GetData())) / sizeof(uint64));
371 Вызывает check(EntityIndex >= 0 && EntityIndex < Entities.Num())
373 Объявляет — TSharedPtr<FEventNode> EventNode = MakeShared<FEventNode>(ProviderEventIndex);
374 Вызывает Events.Emplace(MoveTemp(EventNode))
```

<a id="sym-423527"></a>

## MassInsightsUI::SEntityEventsTableView::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 397 · function

```
void MassInsightsUI::SEntityEventsTableView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 397–412

```
399 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
401 Если (bRebuildTable)
403   Записывает в NextEventIndex значение 0
404   Вызывает Events.Reset()
405   Вызывает FilteredSortedEvents.Reset()
406   Вызывает TreeView->RebuildList()
408   Записывает в bRebuildTable значение false
411 Вызывает IncrementalUpdate()
```

<a id="sym-423528"></a>

## MassInsightsUI::SEntityEventsTableView::ShowColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 414 · function

```
void MassInsightsUI::SEntityEventsTableView::ShowColumn(const FName ColumnId)
```

AST · строки 414–455

```
416 Объявляет — UE::Insights::FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
417 Вызывает Column.Show()
419 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
420 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .FillWidth(Column.GetInitialWidth()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SEntityEventsTableView::GetColumnHeaderText, Column.GetId()) ] ]
441 Объявляет — int32 ColumnIndex = 0;
442 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
443 Объявляет — const int32 NumColumns = HeaderRow->GetColumns().Num();
444 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
446   Объявляет — const SHeaderRow::FColumn& CurrentColumn = HeaderRow->GetColumns()[ColumnIndex];
447   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
448   Если (NewColumnPosition < CurrentColumnPosition)
450     Выходит из ближайшего цикла или switch — break;
454 Вызывает HeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-423529"></a>

## MassInsightsUI::SEntityEventsTableView::GetColumnHeaderText

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 457 · function

```
FText MassInsightsUI::SEntityEventsTableView::GetColumnHeaderText(const FName ColumnId) const
```

AST · строки 457–461

```
459 Объявляет — const UE::Insights::FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
460 Возвращает Column.GetShortName()
```

<a id="sym-423530"></a>

## MassInsightsUI::SEntityEventsTableView::InsightsManager_OnSessionChanged

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 463 · function

```
void MassInsightsUI::SEntityEventsTableView::InsightsManager_OnSessionChanged()
```

AST · строки 463–471

```
465 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
467 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
469 Записывает в Session значение CurrentSession
470 Вызывает Reset()
```

<a id="sym-423531"></a>

## MassInsightsUI::SEntityEventsTableView::Reset

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.cpp, строка 473 · function

```
void MassInsightsUI::SEntityEventsTableView::Reset()
```

AST · строки 473–475

```
474 Пустое тело функции.
```

<a id="sym-423532"></a>

## MassInsightsUI::DECLARE_DELEGATE_OneParam

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 25 · prototype

```
MassInsightsUI::DECLARE_DELEGATE_OneParam(FOnSelectedEntityEvent,const FOnSelectedEntityEventParams &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectedEntityEvent,const FOnSelectedEntityEventParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-423533"></a>

## MassInsightsUI::SEntityEventsTableView::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 33 · function

```
MassInsightsUI::SEntityEventsTableView::SLATE_BEGIN_ARGS(SEntityEventsTableView)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-423534"></a>

## MassInsightsUI::SEntityEventsTableView::SLATE_EVENT

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 34 · prototype

```
MassInsightsUI::SEntityEventsTableView::SLATE_EVENT(FOnSelectedEntityEvent,OnEntityEventSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-423535"></a>

## MassInsightsUI::SEntityEventsTableView::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 39 · prototype

```
void MassInsightsUI::SEntityEventsTableView::Construct(const FArguments & args)
```

[Разбор связанной реализации](symbols-0424.md#sym-423519)

<a id="sym-423536"></a>

## MassInsightsUI::SEntityEventsTableView::SetEntities

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 40 · prototype

```
void MassInsightsUI::SEntityEventsTableView::SetEntities(TConstArrayView<uint64> Entities)
```

[Разбор связанной реализации](symbols-0424.md#sym-423521)

<a id="sym-423537"></a>

## MassInsightsUI::SEntityEventsTableView::FEventNode::FEventNode

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 47 · prototype

```
MassInsightsUI::SEntityEventsTableView::FEventNode::FEventNode(uint64 InProviderEntityIndex)
```

[Разбор связанной реализации](symbols-0424.md#sym-423513)

<a id="sym-423538"></a>

## MassInsightsUI::SEntityEventsTableView::FEventNode::GetDisplayName

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 49 · prototype

```
const FText MassInsightsUI::SEntityEventsTableView::FEventNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423514)

<a id="sym-423539"></a>

## MassInsightsUI::SEntityEventsTableView::FEventNode::GetProviderEventIndex

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 51 · prototype

```
uint64 MassInsightsUI::SEntityEventsTableView::FEventNode::GetProviderEventIndex() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423516)

<a id="sym-423540"></a>

## MassInsightsUI::SEntityEventsTableView::InsightsManager_OnSessionChanged

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 59 · prototype

```
void MassInsightsUI::SEntityEventsTableView::InsightsManager_OnSessionChanged()
```

[Разбор связанной реализации](symbols-0424.md#sym-423530)

<a id="sym-423541"></a>

## MassInsightsUI::SEntityEventsTableView::TreeView_OnSelectionChanged

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 61 · prototype

```
void MassInsightsUI::SEntityEventsTableView::TreeView_OnSelectionChanged(TSharedPtr<FEventNode> EventNode,ESelectInfo::Type Arg) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423518)

<a id="sym-423542"></a>

## MassInsightsUI::SEntityEventsTableView::TreeView_OnGenerateRow

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 62 · prototype

```
TSharedRef<ITableRow> MassInsightsUI::SEntityEventsTableView::TreeView_OnGenerateRow(TSharedPtr<FEventNode> NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0424.md#sym-423522)

<a id="sym-423543"></a>

## MassInsightsUI::SEntityEventsTableView::TreeView_OnGetChildren

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 63 · prototype

```
void MassInsightsUI::SEntityEventsTableView::TreeView_OnGetChildren(TSharedPtr<FEventNode> InParent,TArray<TSharedPtr<FEventNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0424.md#sym-423524)

<a id="sym-423544"></a>

## MassInsightsUI::SEntityEventsTableView::IncrementalUpdate

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 65 · prototype

```
void MassInsightsUI::SEntityEventsTableView::IncrementalUpdate()
```

[Разбор связанной реализации](symbols-0424.md#sym-423525)

<a id="sym-423545"></a>

## MassInsightsUI::SEntityEventsTableView::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 66 · prototype

```
void MassInsightsUI::SEntityEventsTableView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0424.md#sym-423527)

<a id="sym-423546"></a>

## MassInsightsUI::SEntityEventsTableView::ShowColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 67 · prototype

```
void MassInsightsUI::SEntityEventsTableView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0424.md#sym-423528)

<a id="sym-423547"></a>

## MassInsightsUI::SEntityEventsTableView::GetColumnHeaderText

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 68 · prototype

```
FText MassInsightsUI::SEntityEventsTableView::GetColumnHeaderText(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423529)

<a id="sym-423548"></a>

## MassInsightsUI::SEntityEventsTableView::Reset

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SEntityEventsTableView.h, строка 70 · prototype

```
void MassInsightsUI::SEntityEventsTableView::Reset()
```

[Разбор связанной реализации](symbols-0424.md#sym-423531)

<a id="sym-423549"></a>

## MassInsights::SFragmentTableRow::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableRow.cpp, строка 7 · function

```
void MassInsights::SFragmentTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

Границы Ctags · строки 7–13

```
9 Записывает в TablePtr значение InArgs._TablePtr
10 Записывает в FragmentInfoPtr значение InArgs._FragmentInfoPtr
11 Вызывает SetEnabled(true)
12 Вызывает Super::Construct(Super::FArguments(), InOwnerTableView)
```

<a id="sym-423550"></a>

## MassInsights::SFragmentTableRow::GenerateWidgetForColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableRow.cpp, строка 15 · function

```
TSharedRef<SWidget> MassInsights::SFragmentTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

Границы Ctags · строки 15–19

```
17 Возвращает SNew( STextBlock ) .Text(FText::FromString( FragmentInfoPtr->Name ))
```

<a id="sym-423551"></a>

## MassInsights::SFragmentTableRow::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableRow.h, строка 28 · function

```
MassInsights::SFragmentTableRow::SLATE_BEGIN_ARGS(SFragmentTableRow)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-423552"></a>

## MassInsights::SFragmentTableRow::SLATE_ARGUMENT

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableRow.h, строка 29 · prototype

```
MassInsights::SFragmentTableRow::SLATE_ARGUMENT(TSharedPtr<UE::Insights::FTable>,TablePtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-423553"></a>

## MassInsights::SFragmentTableRow::GenerateWidgetForColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableRow.h, строка 35 · prototype

```
TSharedRef<SWidget> MassInsights::SFragmentTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0424.md#sym-423550)

<a id="sym-423554"></a>

## MassInsights::SFragmentTableView::SFragmentTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 18 · function

```
MassInsights::SFragmentTableView::SFragmentTableView()
```

AST · строки 18–21

```
19 Инициализирует — : Table(MakeShared<UE::Insights::FTable>())
20 Пустое тело функции.
```

<a id="sym-423555"></a>

## MassInsights::SFragmentTableView::~SFragmentTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 23 · function

```
MassInsights::SFragmentTableView::~SFragmentTableView()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-423556"></a>

## MassInsights::SFragmentTableView::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 27 · function

```
void MassInsights::SFragmentTableView::Construct(const FArguments & InArgs)
```

AST · строки 27–99

```
29 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Fill) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SAssignNew(TreeView, STreeView<MassInsights::MassFragmentInfoPtr>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&FragmentInfos) .OnGetChildren(this, &SFragmentTableView::TreeView_OnGetChildren) .OnGenerateRow(this, &SFragmentTableView::TreeView_OnGenerateRow) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] ]
50 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
51 Объявляет — TSharedPtr<::Insights::IInsightsManager> InsightsManager = UnrealInsightsModule.GetInsightsManager();
52 Если (InsightsManager.IsValid())
54   Вызывает InsightsManager->GetSessionChangedEvent().AddSP(this, &SFragmentTableView::InsightsManager_OnSessionChanged)
55   Вызывает InsightsManager->GetSessionAnalysisCompletedEvent().AddSP(this, &SFragmentTableView::InsightsManager_OnSessionAnalysisComplete)
58 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
59 Записывает в Session значение CurrentSession
61 Объявляет — TArray<TSharedRef<UE::Insights::FTableColumn>> Columns;
64 Объявляет — using namespace UE::Insights;
65 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FName(TEXT("NameColumn")));
66 Объявляет — FTableColumn& Column = *ColumnRef;
67 Вызывает Column.SetShortName(LOCTEXT("XX", "Name"))
68 Вызывает Column.SetTitleName(LOCTEXT("XX", "Name"))
69 Вызывает Column.SetDescription(LOCTEXT("XX", "Name"))
70 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
71 Вызывает Column.SetInitialWidth(206.0f)
72 Вызывает Column.SetMinWidth(42.0f)
73 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible)
74 Вызывает Column.SetDataType(ETableCellDataType::Text)
75 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FDisplayNameValueGetter>();
76 Вызывает Column.SetValueGetter(Getter)
78 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
79 Вызывает Column.SetValueFormatter(Formatter)
81 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByName>(ColumnRef);
82 Вызывает Column.SetValueSorter(Sorter)
84 Вызывает Column.Show()
86 Вызывает Columns.Add(ColumnRef)
89 Вызывает Table->SetColumns(Columns)
91 Перебор — for (const TSharedRef<UE::Insights::FTableColumn>& ColumnRef : Table->GetColumns())
93   Если (ColumnRef->ShouldBeVisible())
95     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-423557"></a>

## MassInsights::SFragmentTableView::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 101 · function

```
void MassInsights::SFragmentTableView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 101–107

```
103 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
106 Вызывает RebuildTree(false)
```

<a id="sym-423558"></a>

## MassInsights::SFragmentTableView::InsightsManager_OnSessionChanged

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 109 · function

```
void MassInsights::SFragmentTableView::InsightsManager_OnSessionChanged()
```

AST · строки 109–117

```
111 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
113 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
115 Записывает в Session значение CurrentSession
116 Вызывает Reset()
```

<a id="sym-423559"></a>

## MassInsights::SFragmentTableView::InsightsManager_OnSessionAnalysisComplete

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 119 · function

```
void MassInsights::SFragmentTableView::InsightsManager_OnSessionAnalysisComplete()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-423560"></a>

## MassInsights::SFragmentTableView::TreeView_OnGenerateRow

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 123 · function

```
TSharedRef<ITableRow> MassInsights::SFragmentTableView::TreeView_OnGenerateRow(MassInsights::MassFragmentInfoPtr NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 123–132

```
127 Объявляет — TSharedRef<ITableRow> TableRow = SNew(MassInsights::SFragmentTableRow, OwnerTable) .FragmentInfoPtr(NodePtr);
131 Возвращает TableRow
```

<a id="sym-423561"></a>

## MassInsights::SFragmentTableView::TreeView_OnGetChildren

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 134 · function

```
void MassInsights::SFragmentTableView::TreeView_OnGetChildren(MassInsights::MassFragmentInfoPtr InParent,TArray<MassInsights::MassFragmentInfoPtr> & OutChildren)
```

AST · строки 134–139

```
138 Завершает вызов без значения
```

<a id="sym-423562"></a>

## MassInsights::SFragmentTableView::Reset

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 141 · function

```
void MassInsights::SFragmentTableView::Reset()
```

Передаёт управление RebuildTree с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает RebuildTree(true)
```

<a id="sym-423563"></a>

## MassInsights::SFragmentTableView::RebuildTree

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 146 · function

```
void MassInsights::SFragmentTableView::RebuildTree(bool bResync)
```

AST · строки 146–179

```
148 Объявляет — using namespace UE::Mass::Trace;
150 Если (bResync)
152   Вызывает FragmentInfos.Reset()
154 Объявляет — const uint32 PreviousFragmentCount = FragmentInfos.Num();
156 Если (Session.IsValid())
158   Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*Session);
160   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider);
161   Объявляет — const uint32 FragmentCount = static_cast<uint32>(Provider.GetFragmentCount());
163   Если (FragmentCount != PreviousFragmentCount)
165     Вызывает FragmentInfos.SetNum(FragmentCount)
166     Вызывает Provider.EnumerateFragments([this](const FFragmentInfo& FragmentInfo, int32 Index) { MassFragmentInfoPtr InfoPtr = MakeShared<MassFragmentInfoPtr::ElementType>(); InfoPtr->Id = FragmentInfo.Id; InfoPtr->Name = FragmentInfo.Name; InfoPtr->Size = FragmentInfo.Size; InfoPtr->Type = FragmentInfo.Type; FragmentInfos[Index] = InfoPtr; }, PreviousFragmentCount)
176     Вызывает TreeView->RebuildList()
```

<a id="sym-423564"></a>

## MassInsights::SFragmentTableView::RebuildTree::__anon289479610102

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 167 · function

```
MassInsights::SFragmentTableView::RebuildTree::__anon289479610102(const FFragmentInfo& FragmentInfo, int32 Index)
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [this]
168 Объявляет — MassFragmentInfoPtr InfoPtr = MakeShared<MassFragmentInfoPtr::ElementType>();
169 Записывает в InfoPtr->Id значение FragmentInfo.Id
170 Записывает в InfoPtr->Name значение FragmentInfo.Name
171 Записывает в InfoPtr->Size значение FragmentInfo.Size
172 Записывает в InfoPtr->Type значение FragmentInfo.Type
173 Записывает в FragmentInfos[Index] значение InfoPtr
```

<a id="sym-423565"></a>

## MassInsights::SFragmentTableView::ShowColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.cpp, строка 181 · function

```
void MassInsights::SFragmentTableView::ShowColumn(const FName ColumnId)
```

AST · строки 181–222

```
183 Объявляет — UE::Insights::FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
184 Вызывает Column.Show()
186 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
187 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .FillWidth(Column.GetInitialWidth()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Header Text"))) ] ]
208 Объявляет — int32 ColumnIndex = 0;
209 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
210 Объявляет — const int32 NumColumns = TreeViewHeaderRow->GetColumns().Num();
211 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
213   Объявляет — const SHeaderRow::FColumn& CurrentColumn = TreeViewHeaderRow->GetColumns()[ColumnIndex];
214   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
215   Если (NewColumnPosition < CurrentColumnPosition)
217     Выходит из ближайшего цикла или switch — break;
221 Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-423566"></a>

## MassInsights::SFragmentTableView::SFragmentTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 20 · prototype

```
MassInsights::SFragmentTableView::SFragmentTableView()
```

[Разбор связанной реализации](symbols-0424.md#sym-423554)

<a id="sym-423567"></a>

## MassInsights::SFragmentTableView::~SFragmentTableView

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 21 · prototype

```
MassInsights::SFragmentTableView::~SFragmentTableView()
```

[Разбор связанной реализации](symbols-0424.md#sym-423555)

<a id="sym-423568"></a>

## MassInsights::SFragmentTableView::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 23 · function

```
MassInsights::SFragmentTableView::SLATE_BEGIN_ARGS(SFragmentTableView)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-423569"></a>

## MassInsights::SFragmentTableView::SLATE_END_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 24 · prototype

```
MassInsights::SFragmentTableView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-423570"></a>

## MassInsights::SFragmentTableView::Tick

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 28 · prototype

```
void MassInsights::SFragmentTableView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0424.md#sym-423557)

<a id="sym-423571"></a>

## MassInsights::SFragmentTableView::InsightsManager_OnSessionChanged

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 29 · prototype

```
void MassInsights::SFragmentTableView::InsightsManager_OnSessionChanged()
```

[Разбор связанной реализации](symbols-0424.md#sym-423558)

<a id="sym-423572"></a>

## MassInsights::SFragmentTableView::InsightsManager_OnSessionAnalysisComplete

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 30 · prototype

```
void MassInsights::SFragmentTableView::InsightsManager_OnSessionAnalysisComplete()
```

[Разбор связанной реализации](symbols-0424.md#sym-423559)

<a id="sym-423573"></a>

## MassInsights::SFragmentTableView::TreeView_OnGenerateRow

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 31 · prototype

```
TSharedRef<ITableRow> MassInsights::SFragmentTableView::TreeView_OnGenerateRow(MassInsights::MassFragmentInfoPtr NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0424.md#sym-423560)

<a id="sym-423574"></a>

## MassInsights::SFragmentTableView::TreeView_OnGetChildren

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 32 · prototype

```
void MassInsights::SFragmentTableView::TreeView_OnGetChildren(MassInsights::MassFragmentInfoPtr InParent,TArray<MassInsights::MassFragmentInfoPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0424.md#sym-423561)

<a id="sym-423575"></a>

## MassInsights::SFragmentTableView::Reset

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 34 · prototype

```
void MassInsights::SFragmentTableView::Reset()
```

[Разбор связанной реализации](symbols-0424.md#sym-423562)

<a id="sym-423576"></a>

## MassInsights::SFragmentTableView::RebuildTree

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 35 · prototype

```
void MassInsights::SFragmentTableView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0424.md#sym-423563)

<a id="sym-423577"></a>

## MassInsights::SFragmentTableView::ShowColumn

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SFragmentTableView.h, строка 36 · prototype

```
void MassInsights::SFragmentTableView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0424.md#sym-423565)

<a id="sym-423578"></a>

## MassInsights::SMassInsightsAnalysisTab::Construct

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 24 · function

```
void MassInsights::SMassInsightsAnalysisTab::Construct(const FArguments & InArgs)
```

AST · строки 24–187

```
26 Объявляет — using namespace UE::Mass::Trace;
28 Объявляет — TSharedPtr<SHorizontalBox> ViewModeSelectorsBox;
29 Объявляет — TSharedPtr<SWidgetSwitcher> ViewModeSwitcher;
32 Объявляет — TSharedRef<MassInsightsUI::SArchetypeDetails> ArchetypeDetailsRef = SNew(MassInsightsUI::SArchetypeDetails);
34 Записывает в ArchetypesDetails значение ArchetypeDetailsRef
36 Объявляет — TSharedRef<SEntityEventAggregationTableView> EntityTimelineTableViewRef = SNew(SEntityEventAggregationTableView) .OnArchetypeSelected_Lambda([this](uint64 ArchetypeID) { TSharedPtr<MassInsightsUI::SArchetypeDetails> Pinned = ArchetypesDetails.Pin(); if (Pinned) { Pinned->SetArchetype(ArchetypeID); } }) .OnRowSelected_Lambda([this](const FEntityEventSummaryRowSelectedParams& RowData) { TSharedPtr<MassInsightsUI::SEntityEventsTableView> Pinned = TableView.Pin(); if (Pinned) { Pinned->SetEntities(MakeConstArrayView(&RowData.EntityID, 1)); } // Add a time marker when the row is selected - will highlight the first event found // for that entity if (TimingViewSession) { if (RowData.IsSelected) { TimingViewSession->SetTimeMarker(RowData.FirstEventTime); } } });
61 Записывает в EntityTimelineTableView значение EntityTimelineTableViewRef
63 Объявляет — TSharedRef<MassInsightsUI::SEntityEventsTableView> JourneyTableViewRef = SNew(MassInsightsUI::SEntityEventsTableView) .OnEntityEventSelected_Lambda([this](const MassInsightsUI::FOnSelectedEntityEventParams& Params) { TSharedPtr<MassInsightsUI::SArchetypeDetails> Pinned = ArchetypesDetails.Pin(); if (Pinned && AnalysisSession) { TValueOrError<FEntityEventRecord,void> Event = MakeError(); const IMassTraceProvider& Provider = ReadMassTraceProvider(*AnalysisSession); { TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider); Event = Provider.GetEntityEvent(Params.ProviderEventIndex); } if (Event.HasValue()) { Pinned->SetArchetype(Event.GetValue().ArchetypeID); if (TimingViewSession) { TimingViewSession->SetTimeMarker(Event.GetValue().Time); } } } });
92 Записывает в TableView значение JourneyTableViewRef
94 Операция — ChildSlot [ SNew(SVerticalBox) // view mode selection +SVerticalBox::Slot() .AutoHeight() .Padding(8,2) [ SAssignNew(ViewModeSelectorsBox, SHorizontalBox) ] // active view mode panel +SVerticalBox::Slot() .VAlign(VAlign_Fill) .FillHeight(1.0f) .Padding(3) [ SAssignNew(ViewModeSwitcher, SWidgetSwitcher) .WidgetIndex(this, &SMassInsightsAnalysisTab::GetSelectedViewModeIndex) ] ]
119 Объявляет — auto AddViewMode = [this, &ViewModeSelectorsBox, &ViewModeSwitcher]( EViewMode InViewMode, const FText& InText) { // add mode selection button ViewModeSelectorsBox->AddSlot() .AutoWidth() .Padding(4) [ SNew(SCheckBox) .Style(&FAppStyle::GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked( this, &SMassInsightsAnalysisTab::IsViewModeSelected, InViewMode ) .OnCheckStateChanged( this, &SMassInsightsAnalysisTab::OnViewModeCheckStateChange, InViewMode ) [ SNew(STextBlock) .Text(InText) ] ]; // return a new slot for the mode's panel return ViewModeSwitcher->AddSlot(); };
142 Операция — AddViewMode(EViewMode::EntityEvents, LOCTEXT("ViewModeTab_Entities", "Entity Events")) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Value(0.6) [ SNew(SBorder) .Padding(4) [ EntityTimelineTableViewRef ] ] +SSplitter::Slot() .Value(0.4) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(0.5) [ SNew(SBorder) .Padding(4) [ JourneyTableViewRef ] ] +SSplitter::Slot() .Value(0.5) [ SNew(SBorder) .Padding(4) [ ArchetypeDetailsRef ] ] ] ]
183 Операция — AddViewMode(EViewMode::Fragments, LOCTEXT("ViewMode_Fragments", "Fragments")) [ SAssignNew(FragmentTableView, SFragmentTableView) ]
```

<a id="sym-423579"></a>

## MassInsights::SMassInsightsAnalysisTab::Construct::__anon7b4bff820102

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 39 · function

```
MassInsights::SMassInsightsAnalysisTab::Construct::__anon7b4bff820102(uint64 ArchetypeID)
```

Лямбда AST · строки 39–42

```
38 Захват лямбды — [this]
40 Объявляет — TSharedPtr<MassInsightsUI::SArchetypeDetails> Pinned = ArchetypesDetails.Pin();
41 Если (Pinned)
41   Вызывает Pinned->SetArchetype(ArchetypeID)
```

<a id="sym-423580"></a>

## MassInsights::SMassInsightsAnalysisTab::Construct::__anon7b4bff820202

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 44 · function

```
MassInsights::SMassInsightsAnalysisTab::Construct::__anon7b4bff820202(const FEntityEventSummaryRowSelectedParams& RowData)
```

Лямбда AST · строки 44–60

```
43 Захват лямбды — [this]
45 Объявляет — TSharedPtr<MassInsightsUI::SEntityEventsTableView> Pinned = TableView.Pin();
46 Если (Pinned)
48   Вызывает Pinned->SetEntities(MakeConstArrayView(&RowData.EntityID, 1))
53 Если (TimingViewSession)
55   Если (RowData.IsSelected)
57     Вызывает TimingViewSession->SetTimeMarker(RowData.FirstEventTime)
```

<a id="sym-423581"></a>

## MassInsights::SMassInsightsAnalysisTab::Construct::__anon7b4bff820302

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 66 · function

```
MassInsights::SMassInsightsAnalysisTab::Construct::__anon7b4bff820302(const MassInsightsUI::FOnSelectedEntityEventParams& Params)
```

Лямбда AST · строки 66–91

```
65 Захват лямбды — [this]
67 Объявляет — TSharedPtr<MassInsightsUI::SArchetypeDetails> Pinned = ArchetypesDetails.Pin();
68 Если (Pinned && AnalysisSession)
71   Объявляет — TValueOrError<FEntityEventRecord,void> Event = MakeError();
72   Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*AnalysisSession);
74   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScopeLock(Provider);
76   Записывает в Event значение Provider.GetEntityEvent(Params.ProviderEventIndex)
79   Если (Event.HasValue())
81     Вызывает Pinned->SetArchetype(Event.GetValue().ArchetypeID)
83     Если (TimingViewSession)
85       Вызывает TimingViewSession->SetTimeMarker(Event.GetValue().Time)
```

<a id="sym-423582"></a>

## MassInsights::SMassInsightsAnalysisTab::Construct::__anon7b4bff820402

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 120 · function

```
MassInsights::SMassInsightsAnalysisTab::Construct::__anon7b4bff820402( EViewMode InViewMode, const FText& InText)
```

Лямбда AST · строки 120–138

```
119 Захват лямбды — [this, &ViewModeSelectorsBox, &ViewModeSwitcher]
122 Операция — ViewModeSelectorsBox->AddSlot() .AutoWidth() .Padding(4) [ SNew(SCheckBox) .Style(&FAppStyle::GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked( this, &SMassInsightsAnalysisTab::IsViewModeSelected, InViewMode ) .OnCheckStateChanged( this, &SMassInsightsAnalysisTab::OnViewModeCheckStateChange, InViewMode ) [ SNew(STextBlock) .Text(InText) ] ]
137 Возвращает ViewModeSwitcher->AddSlot()
```

<a id="sym-423583"></a>

## MassInsights::SMassInsightsAnalysisTab::SetSession

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 189 · function

```
void MassInsights::SMassInsightsAnalysisTab::SetSession(UE::Insights::Timing::ITimingViewSession * InTimingViewSession,const TraceServices::IAnalysisSession * InAnalysisSession)
```

AST · строки 189–205

```
192 Если (TimingViewSession == InTimingViewSession)
194   Завершает вызов без значения
197 Если (TimingViewSession)
199   Вызывает TimingViewSession->OnSelectionChanged().RemoveAll(this)
200   Вызывает TimingViewSession->OnSelectedEventChanged().RemoveAll(this)
203 Записывает в TimingViewSession значение InTimingViewSession
204 Записывает в AnalysisSession значение InAnalysisSession
```

<a id="sym-423584"></a>

## MassInsights::SMassInsightsAnalysisTab::GetSelectedViewModeIndex

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 207 · function

```
int32 MassInsights::SMassInsightsAnalysisTab::GetSelectedViewModeIndex() const
```

AST · строки 207–210

```
209 Возвращает (int32)ViewMode
```

<a id="sym-423585"></a>

## MassInsights::SMassInsightsAnalysisTab::IsViewModeSelected

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 212 · function

```
ECheckBoxState MassInsights::SMassInsightsAnalysisTab::IsViewModeSelected(EViewMode InMode) const
```

AST · строки 212–215

```
214 Возвращает (InMode == ViewMode) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-423586"></a>

## MassInsights::SMassInsightsAnalysisTab::OnViewModeCheckStateChange

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 217 · function

```
void MassInsights::SMassInsightsAnalysisTab::OnViewModeCheckStateChange(ECheckBoxState State,EViewMode Mode)
```

AST · строки 217–223

```
219 Если (State == ECheckBoxState::Checked)
221   Записывает в ViewMode значение Mode
```

<a id="sym-423587"></a>

## MassInsights::SMassInsightsAnalysisTab::IsSessionSet

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.cpp, строка 225 · function

```
bool MassInsights::SMassInsightsAnalysisTab::IsSessionSet() const
```

AST · строки 225–228

```
227 Возвращает TimingViewSession && AnalysisSession
```

<a id="sym-423588"></a>

## MassInsights::SMassInsightsAnalysisTab::SLATE_BEGIN_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.h, строка 33 · function

```
MassInsights::SMassInsightsAnalysisTab::SLATE_BEGIN_ARGS(SMassInsightsAnalysisTab)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-423589"></a>

## MassInsights::SMassInsightsAnalysisTab::SLATE_END_ARGS

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.h, строка 34 · prototype

```
MassInsights::SMassInsightsAnalysisTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-423590"></a>

## MassInsights::SMassInsightsAnalysisTab::SetSession

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.h, строка 38 · prototype

```
void MassInsights::SMassInsightsAnalysisTab::SetSession(UE::Insights::Timing::ITimingViewSession * InTimingViewSession,const TraceServices::IAnalysisSession * InAnalysisSession)
```

[Разбор связанной реализации](symbols-0424.md#sym-423583)

<a id="sym-423591"></a>

## MassInsights::SMassInsightsAnalysisTab::IsSessionSet

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.h, строка 41 · prototype

```
bool MassInsights::SMassInsightsAnalysisTab::IsSessionSet() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423587)

<a id="sym-423592"></a>

## MassInsights::SMassInsightsAnalysisTab::GetSelectedViewModeIndex

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.h, строка 50 · prototype

```
int32 MassInsights::SMassInsightsAnalysisTab::GetSelectedViewModeIndex() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423584)

<a id="sym-423593"></a>

## MassInsights::SMassInsightsAnalysisTab::IsViewModeSelected

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.h, строка 51 · prototype

```
ECheckBoxState MassInsights::SMassInsightsAnalysisTab::IsViewModeSelected(EViewMode ViewMode) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423585)

<a id="sym-423594"></a>

## MassInsights::SMassInsightsAnalysisTab::OnViewModeCheckStateChange

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUI/Widgets/SMassInsightsAnalysisTab.h, строка 52 · prototype

```
void MassInsights::SMassInsightsAnalysisTab::OnViewModeCheckStateChange(ECheckBoxState State,EViewMode Mode)
```

[Разбор связанной реализации](symbols-0424.md#sym-423586)

<a id="sym-423595"></a>

## MassInsightsUI::FMassInsightsUIModule::Get

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.cpp, строка 18 · function

```
FMassInsightsUIModule & MassInsightsUI::FMassInsightsUIModule::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает FModuleManager::LoadModuleChecked<FMassInsightsUIModule>("MassInsightsUI")
```

<a id="sym-423596"></a>

## MassInsightsUI::FMassInsightsUIModule::StartupModule

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.cpp, строка 23 · function

```
void MassInsightsUI::FMassInsightsUIModule::StartupModule()
```

AST · строки 23–30

```
25 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
27 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
28 Объявляет — FOnRegisterMajorTabExtensions& TimingProfilerLayoutExtension = UnrealInsightsModule.OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
29 Вызывает TimingProfilerLayoutExtension.AddRaw(this, &FMassInsightsUIModule::RegisterLayoutExtension)
```

<a id="sym-423597"></a>

## MassInsightsUI::FMassInsightsUIModule::ShutdownModule

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.cpp, строка 32 · function

```
void MassInsightsUI::FMassInsightsUIModule::ShutdownModule()
```

AST · строки 32–35

```
34 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-423598"></a>

## MassInsightsUI::FMassInsightsUIModule::GetAnalysisTab

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.cpp, строка 37 · function

```
TSharedPtr<MassInsights::SMassInsightsAnalysisTab> MassInsightsUI::FMassInsightsUIModule::GetAnalysisTab()
```

Возвращает результат AnalysisTab.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает AnalysisTab.Pin()
```

<a id="sym-423599"></a>

## MassInsightsUI::FMassInsightsUIModule::RegisterLayoutExtension

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.cpp, строка 47 · function

```
void MassInsightsUI::FMassInsightsUIModule::RegisterLayoutExtension(FInsightsMajorTabExtender & Extender)
```

AST · строки 47–79

```
49 Записывает в InsightsTabManager значение Extender.GetTabManager()
51 Объявляет — FMinorTabConfig& MinorTabConfig = Extender.AddMinorTabConfig();
52 Записывает в MinorTabConfig.TabId значение Private::FrameViewTab
53 Записывает в MinorTabConfig.TabLabel значение LOCTEXT("MassInsightsTabTitle", "Mass Insights")
54 Записывает в MinorTabConfig.TabTooltip значение LOCTEXT("MassInsightsTabTitleTooltip", "Tooltip here")
55 Записывает в MinorTabConfig.TabIcon значение FSlateIcon(MassInsights::FMassInsightsStyle::Get().GetStyleSetName(), "MassInsights.Icon.Small")
56 Записывает в MinorTabConfig.WorkspaceGroup значение Extender.GetWorkspaceGroup()
57 Записывает в MinorTabConfig.OnSpawnTab значение FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { TSharedRef<MassInsights::SMassInsightsAnalysisTab> Content = SNew(MassInsights::SMassInsightsAnalysisTab); AnalysisTab = Content; const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(2.0)) [ Content ] ]; return DockTab; })
76 Вызывает Extender.GetLayoutExtender().ExtendLayout(FTimingProfilerTabs::TimersID , ELayoutExtensionPosition::Before , FTabManager::FTab(Private::FrameViewTab, ETabState::ClosedTab))
```

<a id="sym-423600"></a>

## MassInsightsUI::FMassInsightsUIModule::RegisterLayoutExtension::__anon0870c2c80102

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.cpp, строка 58 · function

```
MassInsightsUI::FMassInsightsUIModule::RegisterLayoutExtension::__anon0870c2c80102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 58–74

```
57 Захват лямбды — [this]
59 Объявляет — TSharedRef<MassInsights::SMassInsightsAnalysisTab> Content = SNew(MassInsights::SMassInsightsAnalysisTab);
60 Записывает в AnalysisTab значение Content
62 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(2.0)) [ Content ] ];
73 Возвращает DockTab
```

<a id="sym-423601"></a>

## IMPLEMENT_MODULE

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.cpp, строка 83 · prototype

```
IMPLEMENT_MODULE(MassInsightsUI::FMassInsightsUIModule,MassInsightsUI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-423602"></a>

## MassInsightsUI::FMassInsightsUIModule::StartupModule

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.h, строка 23 · prototype

```
void MassInsightsUI::FMassInsightsUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0424.md#sym-423596)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-423603"></a>

## MassInsightsUI::FMassInsightsUIModule::ShutdownModule

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.h, строка 24 · prototype

```
void MassInsightsUI::FMassInsightsUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0424.md#sym-423597)

<a id="sym-423604"></a>

## MassInsightsUI::FMassInsightsUIModule::Get

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.h, строка 27 · prototype

```
FMassInsightsUIModule & MassInsightsUI::FMassInsightsUIModule::Get()
```

[Разбор связанной реализации](symbols-0424.md#sym-423595)

<a id="sym-423605"></a>

## MassInsightsUI::FMassInsightsUIModule::GetAnalysisTab

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.h, строка 29 · prototype

```
TSharedPtr<MassInsights::SMassInsightsAnalysisTab> MassInsightsUI::FMassInsightsUIModule::GetAnalysisTab()
```

[Разбор связанной реализации](symbols-0424.md#sym-423598)

<a id="sym-423606"></a>

## MassInsightsUI::FMassInsightsUIModule::RegisterLayoutExtension

Plugins/MassInsights/Source/MassInsightsUI/Private/MassInsightsUIModule.h, строка 32 · prototype

```
void MassInsightsUI::FMassInsightsUIModule::RegisterLayoutExtension(FInsightsMajorTabExtender & Extender)
```

[Разбор связанной реализации](symbols-0424.md#sym-423599)

<a id="sym-423607"></a>

## FVideoDecoderOutputAPVElectra::~FVideoDecoderOutputAPVElectra

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 46 · function

```
FVideoDecoderOutputAPVElectra::~FVideoDecoderOutputAPVElectra()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-423608"></a>

## FVideoDecoderOutputAPVElectra::GetPTS

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 50 · function

```
FTimespan FVideoDecoderOutputAPVElectra::GetPTS() const
```

AST · строки 50–53

```
52 Возвращает PTS
```

<a id="sym-423609"></a>

## FVideoDecoderOutputAPVElectra::GetUserValue

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 54 · function

```
uint64 FVideoDecoderOutputAPVElectra::GetUserValue() const
```

AST · строки 54–57

```
56 Возвращает UserValue
```

<a id="sym-423610"></a>

## FVideoDecoderOutputAPVElectra::GetOutputType

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 59 · function

```
EOutputType FVideoDecoderOutputAPVElectra::GetOutputType() const
```

AST · строки 59–62

```
61 Возвращает EOutputType::Output
```

<a id="sym-423611"></a>

## FVideoDecoderOutputAPVElectra::GetWidth

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 64 · function

```
int32 FVideoDecoderOutputAPVElectra::GetWidth() const
```

AST · строки 64–67

```
66 Возвращает Width
```

<a id="sym-423612"></a>

## FVideoDecoderOutputAPVElectra::GetHeight

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 68 · function

```
int32 FVideoDecoderOutputAPVElectra::GetHeight() const
```

AST · строки 68–71

```
70 Возвращает Height
```

<a id="sym-423613"></a>

## FVideoDecoderOutputAPVElectra::GetDecodedWidth

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 72 · function

```
int32 FVideoDecoderOutputAPVElectra::GetDecodedWidth() const
```

AST · строки 72–75

```
74 Возвращает DecodedWidth
```

<a id="sym-423614"></a>

## FVideoDecoderOutputAPVElectra::GetDecodedHeight

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 76 · function

```
int32 FVideoDecoderOutputAPVElectra::GetDecodedHeight() const
```

AST · строки 76–79

```
78 Возвращает DecodedHeight
```

<a id="sym-423615"></a>

## FVideoDecoderOutputAPVElectra::GetCropValues

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 80 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputAPVElectra::GetCropValues() const
```

AST · строки 80–83

```
82 Возвращает Crop
```

<a id="sym-423616"></a>

## FVideoDecoderOutputAPVElectra::GetAspectRatioW

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 84 · function

```
int32 FVideoDecoderOutputAPVElectra::GetAspectRatioW() const
```

AST · строки 84–87

```
86 Возвращает AspectW
```

<a id="sym-423617"></a>

## FVideoDecoderOutputAPVElectra::GetAspectRatioH

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 88 · function

```
int32 FVideoDecoderOutputAPVElectra::GetAspectRatioH() const
```

AST · строки 88–91

```
90 Возвращает AspectH
```

<a id="sym-423618"></a>

## FVideoDecoderOutputAPVElectra::GetFrameRateNumerator

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 92 · function

```
int32 FVideoDecoderOutputAPVElectra::GetFrameRateNumerator() const
```

AST · строки 92–95

```
94 Возвращает FrameRateN
```

<a id="sym-423619"></a>

## FVideoDecoderOutputAPVElectra::GetFrameRateDenominator

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 96 · function

```
int32 FVideoDecoderOutputAPVElectra::GetFrameRateDenominator() const
```

AST · строки 96–99

```
98 Возвращает FrameRateD
```

<a id="sym-423620"></a>

## FVideoDecoderOutputAPVElectra::GetNumberOfBits

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 100 · function

```
int32 FVideoDecoderOutputAPVElectra::GetNumberOfBits() const
```

AST · строки 100–103

```
102 Возвращает NumBits
```

<a id="sym-423621"></a>

## FVideoDecoderOutputAPVElectra::GetExtraValues

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 104 · function

```
void FVideoDecoderOutputAPVElectra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-423622"></a>

## FVideoDecoderOutputAPVElectra::GetPlatformOutputHandle

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 108 · function

```
void * FVideoDecoderOutputAPVElectra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 108–115

```
110 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
112   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputAPVElectra*>(this))
114 Возвращает nullptr
```

<a id="sym-423623"></a>

## FVideoDecoderOutputAPVElectra::CopyPlatformImage

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 116 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputAPVElectra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 116–119

```
118 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-423624"></a>

## FVideoDecoderOutputAPVElectra::GetCodec4CC

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 122 · function

```
uint32 FVideoDecoderOutputAPVElectra::GetCodec4CC() const
```

AST · строки 122–125

```
124 Возвращает Codec4CC
```

<a id="sym-423625"></a>

## FVideoDecoderOutputAPVElectra::GetNumberOfBuffers

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 126 · function

```
int32 FVideoDecoderOutputAPVElectra::GetNumberOfBuffers() const
```

AST · строки 126–129

```
128 Возвращает NumBuffers
```

<a id="sym-423626"></a>

## FVideoDecoderOutputAPVElectra::GetBufferDataByIndex

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 130 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputAPVElectra::GetBufferDataByIndex(int32 InBufferIndex) const
```

AST · строки 130–141

```
132 Если (InBufferIndex == 0)
134   Возвращает Buffers[EBufferType::Buffer_Color].Buffer
136 Иначе
136   Если (InBufferIndex == 1)
138     Возвращает Buffers[EBufferType::Buffer_Alpha].Buffer
140 Возвращает nullptr
```

<a id="sym-423627"></a>

## FVideoDecoderOutputAPVElectra::GetBufferTextureByIndex

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 142 · function

```
void * FVideoDecoderOutputAPVElectra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 142–145

```
144 Возвращает nullptr
```

<a id="sym-423628"></a>

## FVideoDecoderOutputAPVElectra::GetBufferTextureSyncByIndex

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 146 · function

```
bool FVideoDecoderOutputAPVElectra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–149

```
148 Возвращает false
```

<a id="sym-423629"></a>

## FVideoDecoderOutputAPVElectra::GetBufferFormatByIndex

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 151 · function

```
EPixelFormat FVideoDecoderOutputAPVElectra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 151–162

```
153 Если (InBufferIndex == 0)
155   Возвращает Buffers[EBufferType::Buffer_Color].BufferFormat
157 Иначе
157   Если (InBufferIndex == 1)
159     Возвращает Buffers[EBufferType::Buffer_Alpha].BufferFormat
161 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-423630"></a>

## FVideoDecoderOutputAPVElectra::GetBufferEncodingByIndex

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 163 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputAPVElectra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 163–174

```
165 Если (InBufferIndex == 0)
167   Возвращает Buffers[EBufferType::Buffer_Color].BufferEncoding
169 Иначе
169   Если (InBufferIndex == 1)
171     Возвращает Buffers[EBufferType::Buffer_Alpha].BufferEncoding
173 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-423631"></a>

## FVideoDecoderOutputAPVElectra::GetBufferPitchByIndex

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 175 · function

```
int32 FVideoDecoderOutputAPVElectra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 175–186

```
177 Если (InBufferIndex == 0)
179   Возвращает Buffers[EBufferType::Buffer_Color].Pitch
181 Иначе
181   Если (InBufferIndex == 1)
183     Возвращает Buffers[EBufferType::Buffer_Alpha].Pitch
185 Возвращает 0
```

<a id="sym-423632"></a>

## FVideoDecoderAPVElectra::GetConfigurationOptions

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 227 · function

```
void FVideoDecoderAPVElectra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 227–231

```
229 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
230 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
```

<a id="sym-423633"></a>

## FVideoDecoderAPVElectra::FVideoDecoderAPVElectra

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 233 · prototype

```
FVideoDecoderAPVElectra::FVideoDecoderAPVElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0424.md#sym-423665)

<a id="sym-423634"></a>

## FVideoDecoderAPVElectra::~FVideoDecoderAPVElectra

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 234 · prototype

```
FVideoDecoderAPVElectra::~FVideoDecoderAPVElectra()
```

[Разбор связанной реализации](symbols-0424.md#sym-423666)

<a id="sym-423635"></a>

## FVideoDecoderAPVElectra::GetType

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 236 · function

```
IElectraDecoder::EType FVideoDecoderAPVElectra::GetType() const
```

AST · строки 236–239

```
238 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-423636"></a>

## FVideoDecoderAPVElectra::GetFeatures

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 241 · prototype

```
void FVideoDecoderAPVElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423667)

<a id="sym-423637"></a>

## FVideoDecoderAPVElectra::GetError

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 243 · prototype

```
FError FVideoDecoderAPVElectra::GetError() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423668)

<a id="sym-423638"></a>

## FVideoDecoderAPVElectra::Close

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 245 · prototype

```
void FVideoDecoderAPVElectra::Close()
```

[Разбор связанной реализации](symbols-0424.md#sym-423670)

<a id="sym-423639"></a>

## FVideoDecoderAPVElectra::IsCompatibleWith

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 246 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderAPVElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0424.md#sym-423671)

<a id="sym-423640"></a>

## FVideoDecoderAPVElectra::ResetToCleanStart

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 247 · prototype

```
bool FVideoDecoderAPVElectra::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0424.md#sym-423672)

<a id="sym-423641"></a>

## FVideoDecoderAPVElectra::DecodeAccessUnit

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 249 · prototype

```
EDecoderError FVideoDecoderAPVElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0424.md#sym-423673)

<a id="sym-423642"></a>

## FVideoDecoderAPVElectra::SendEndOfData

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 250 · prototype

```
EDecoderError FVideoDecoderAPVElectra::SendEndOfData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423674)

<a id="sym-423643"></a>

## FVideoDecoderAPVElectra::Flush

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 251 · prototype

```
EDecoderError FVideoDecoderAPVElectra::Flush()
```

[Разбор связанной реализации](symbols-0424.md#sym-423675)

<a id="sym-423644"></a>

## FVideoDecoderAPVElectra::HaveOutput

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 252 · prototype

```
EOutputStatus FVideoDecoderAPVElectra::HaveOutput()
```

[Разбор связанной реализации](symbols-0424.md#sym-423676)

<a id="sym-423645"></a>

## FVideoDecoderAPVElectra::GetOutput

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 253 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderAPVElectra::GetOutput()
```

[Разбор связанной реализации](symbols-0424.md#sym-423677)

<a id="sym-423646"></a>

## FVideoDecoderAPVElectra::CreateBitstreamProcessor

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 255 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderAPVElectra::CreateBitstreamProcessor()
```

AST · строки 255–260

```
257 Объявляет — TMap<FString, FVariant> DecoderFeatures;
258 Вызывает GetFeatures(DecoderFeatures)
259 Возвращает FElectraDecoderBitstreamProcessorAPV::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-423647"></a>

## FVideoDecoderAPVElectra::Suspend

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 262 · function

```
void FVideoDecoderAPVElectra::Suspend()
```

AST · строки 262–263

```
263 Пустое тело функции.
```

<a id="sym-423648"></a>

## FVideoDecoderAPVElectra::Resume

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 264 · function

```
void FVideoDecoderAPVElectra::Resume()
```

AST · строки 264–265

```
265 Пустое тело функции.
```

<a id="sym-423649"></a>

## FVideoDecoderAPVElectra::PostError

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 268 · prototype

```
bool FVideoDecoderAPVElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0424.md#sym-423669)

<a id="sym-423650"></a>

## FVideoDecoderAPVElectra::CreateDecoder

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 270 · prototype

```
int32 FVideoDecoderAPVElectra::CreateDecoder()
```

[Разбор связанной реализации](symbols-0424.md#sym-423678)

<a id="sym-423651"></a>

## FVideoDecoderAPVElectra::DestroyDecoder

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 271 · prototype

```
void FVideoDecoderAPVElectra::DestroyDecoder()
```

[Разбор связанной реализации](symbols-0424.md#sym-423679)

<a id="sym-423652"></a>

## FAPVVideoDecoderElectraFactory::~FAPVVideoDecoderElectraFactory

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 295 · function

```
FAPVVideoDecoderElectraFactory::~FAPVVideoDecoderElectraFactory()
```

AST · строки 295–296

```
296 Пустое тело функции.
```

<a id="sym-423653"></a>

## FAPVVideoDecoderElectraFactory::FAPVVideoDecoderElectraFactory

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 298 · function

```
FAPVVideoDecoderElectraFactory::FAPVVideoDecoderElectraFactory()
```

AST · строки 298–303

```
300 Объявляет — unsigned int Ver = 0;
301 Записывает в Version значение ANSI_TO_TCHAR(oapv_version(&Ver))
302 Записывает в Name значение TEXT("OpenAPV")
```

<a id="sym-423654"></a>

## FAPVVideoDecoderElectraFactory::GetListOfFactories

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 305 · function

```
void FAPVVideoDecoderElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 305–308

```
307 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-423655"></a>

## FAPVVideoDecoderElectraFactory::GetConfigurationOptions

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 310 · function

```
void FAPVVideoDecoderElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderAPVElectra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает FVideoDecoderAPVElectra::GetConfigurationOptions(OutOptions)
```

<a id="sym-423656"></a>

## FAPVVideoDecoderElectraFactory::SupportsDecoding

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 315 · function

```
int32 FAPVVideoDecoderElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 315–342

```
317 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
319   Возвращает 0
321 Выбор ветви — switch(InCodecFormat.FourCC)
323   Ветка ElectraDecodersUtil::Make4CC('a','p','v','1')
325     Если (InCodecFormat.HumanReadableFormatInfo.IsEmpty())
327       Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, FVariant(FString(TEXT("Advanced Professional Video (APV)"))))
329     Иначе
331       Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, InCodecFormat.HumanReadableFormatInfo)
333     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::IsEveryFrameKeyframe, FVariant(true))
334     Возвращает 1
336   Ветка default
338     Выходит из ближайшего цикла или switch — break;
341 Возвращает 0
```

<a id="sym-423657"></a>

## FAPVVideoDecoderElectraFactory::CreateDecoder

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 344 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FAPVVideoDecoderElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 344–347

```
346 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderAPVElectra, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-423658"></a>

## FAPVVideoDecoderElectraFactory::GetProviderInformation

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 350 · function

```
const IProviderInformation & FAPVVideoDecoderElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 350–351

```
351 Возвращает *this
```

<a id="sym-423659"></a>

## FAPVVideoDecoderElectraFactory::GetName

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 352 · function

```
FString FAPVVideoDecoderElectraFactory::GetName() const
```

AST · строки 352–353

```
353 Возвращает Name
```

<a id="sym-423660"></a>

## FAPVVideoDecoderElectraFactory::GetVersion

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 354 · function

```
FString FAPVVideoDecoderElectraFactory::GetVersion() const
```

AST · строки 354–355

```
355 Возвращает Version
```

<a id="sym-423661"></a>

## FAPVVideoDecoderElectraFactory::GetImplementation

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 356 · function

```
FString FAPVVideoDecoderElectraFactory::GetImplementation() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–357

```
357 Возвращает FString()
```

<a id="sym-423662"></a>

## FAPVVideoDecoderElectraFactory::GetVendor

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 358 · function

```
FString FAPVVideoDecoderElectraFactory::GetVendor() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–359

```
359 Возвращает FString()
```

<a id="sym-423663"></a>

## FElectraMediaAPVDecoder::Startup

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 372 · function

```
void FElectraMediaAPVDecoder::Startup()
```

AST · строки 372–382

```
375 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
378 Вызывает check(!FAPVVideoDecoderElectraFactory::Self.IsValid())
379 Записывает в FAPVVideoDecoderElectraFactory::Self значение MakeShared<FAPVVideoDecoderElectraFactory, ESPMode::ThreadSafe>()
381 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FAPVVideoDecoderElectraFactory::Self.Get())
```

<a id="sym-423664"></a>

## FElectraMediaAPVDecoder::Shutdown

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 384 · function

```
void FElectraMediaAPVDecoder::Shutdown()
```

AST · строки 384–388

```
386 Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FAPVVideoDecoderElectraFactory::Self.Get())
387 Вызывает FAPVVideoDecoderElectraFactory::Self.Reset()
```

<a id="sym-423665"></a>

## FVideoDecoderAPVElectra::FVideoDecoderAPVElectra

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 394 · function

```
FVideoDecoderAPVElectra::FVideoDecoderAPVElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 394–404

```
395 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
398 Если (InitialCodecFormat.Type == Electra::FCodecTypeFormat::EType::Video && InitialCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
400   Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(InitialCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
401   Записывает в AspectW значение (int32) vid.AspectRatioW
402   Записывает в AspectH значение (int32) vid.AspectRatioH
```

<a id="sym-423666"></a>

## FVideoDecoderAPVElectra::~FVideoDecoderAPVElectra

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 406 · function

```
FVideoDecoderAPVElectra::~FVideoDecoderAPVElectra()
```

AST · строки 406–412

```
409 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
411 Вызывает Close()
```

<a id="sym-423667"></a>

## FVideoDecoderAPVElectra::GetFeatures

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 414 · function

```
void FVideoDecoderAPVElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 414–417

```
416 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-423668"></a>

## FVideoDecoderAPVElectra::GetError

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 419 · function

```
IElectraDecoder::FError FVideoDecoderAPVElectra::GetError() const
```

AST · строки 419–422

```
421 Возвращает LastError
```

<a id="sym-423669"></a>

## FVideoDecoderAPVElectra::PostError

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 424 · function

```
bool FVideoDecoderAPVElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 424–430

```
426 Записывает в LastError.Code значение Code
427 Записывает в LastError.SdkCode значение ApiReturnValue
428 Записывает в LastError.Message значение MoveTemp(Message)
429 Возвращает false
```

<a id="sym-423670"></a>

## FVideoDecoderAPVElectra::Close

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 432 · function

```
void FVideoDecoderAPVElectra::Close()
```

AST · строки 432–437

```
434 Вызывает ResetToCleanStart()
436 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-423671"></a>

## FVideoDecoderAPVElectra::IsCompatibleWith

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 439 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderAPVElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 439–442

```
441 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-423672"></a>

## FVideoDecoderAPVElectra::ResetToCleanStart

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 444 · function

```
bool FVideoDecoderAPVElectra::ResetToCleanStart()
```

AST · строки 444–450

```
446 Записывает в bFlushPending значение false
447 Вызывает CurrentOutput.Reset()
448 Вызывает DestroyDecoder()
449 Возвращает true
```

<a id="sym-423673"></a>

## FVideoDecoderAPVElectra::DecodeAccessUnit

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 453 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAPVElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 453–667

```
456 Если (LastError.IsSet())
458   Возвращает IElectraDecoder::EDecoderError::Error
462 Если (bFlushPending)
464   Возвращает IElectraDecoder::EDecoderError::EndOfData
469 Если (CurrentOutput.IsValid())
471   Возвращает IElectraDecoder::EDecoderError::NoBuffer
474 Если (!DecoderInstance)
476   Объявляет — int32 Result = CreateDecoder();
477   Если (Result)
479     Вызывает PostError(Result, TEXT("Failed to create APV decoder"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
480     Возвращает IElectraDecoder::EDecoderError::Error
485 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize > 4)
487   Объявляет — TArray<ElectraDecodersUtil::APVVideo::FFramePBUInfo> FramePBUs;
488   Вызывает ElectraDecodersUtil::APVVideo::ParseAUIntoFramePBUSubsamples(FramePBUs, MakeConstArrayView<uint8>(reinterpret_cast<const uint8*>(InInputAccessUnit.Data), InInputAccessUnit.DataSize))
490   Если (FramePBUs.IsEmpty())
492     Вызывает PostError(0, TEXT("Failed to parse APV access unit for frame PBUs"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
493     Возвращает IElectraDecoder::EDecoderError::Error
496   Объявляет — ElectraDecodersUtil::APVVideo::FFrameInfo FrameInfo;
497   Если (!ElectraDecodersUtil::APVVideo::ParseFrameHeader(FrameInfo, MakeConstArrayView<uint8>(reinterpret_cast<const uint8*>(InInputAccessUnit.Data) + 4 + FramePBUs[0].PBUOffset, FramePBUs[0].PBUSize - 4)))
499     Вызывает PostError(0, TEXT("Failed to parse first APV frame PBU in access unit"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
500     Возвращает IElectraDecoder::EDecoderError::Error
502   Если (FrameInfo.BitDepthMinus8 != 2 || FrameInfo.ChromaFormatIDC != 2)
504     Вызывает PostError(0, TEXT("Unsupported APV frame format (bitdepth or chroma format)"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
505     Возвращает IElectraDecoder::EDecoderError::Error
508   Объявляет — oapv_frms_t OutFrames;
509   Вызывает FMemory::Memzero(OutFrames)
510   Записывает в OutFrames.num_frms значение 1
511   Объявляет — oapv_frm_t* of = &OutFrames.frm[0];
514   Объявляет — int ColorSpace = OAPV_CS_SET(OAPV_CF_PLANAR2, 10, 0);
516   Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> DecodedP010Buffer = MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>();
517   Объявляет — int32 OutputW = Align(FrameInfo.FrameWidth, OAPV_MB_W);
518   Объявляет — int32 OutputH = Align(FrameInfo.FrameHeight, OAPV_MB_H);
519   Вызывает DecodedP010Buffer->AddUninitialized(OutputW * OutputH * sizeof(uint16) * 2)
521   Объявляет — oapv_imgb_t ib;
522   Вызывает FMemory::Memzero(ib)
523   Записывает в ib.w[0] значение FrameInfo.FrameWidth
524   Записывает в ib.h[0] значение FrameInfo.FrameHeight
525   Объявляет — int bd = OAPV_CS_GET_BYTE_DEPTH(ColorSpace);
527   Записывает в ib.w[1] значение ib.w[0]
528   Записывает в ib.h[1] значение ib.h[0]
529   Записывает в ib.np значение 2
530   Объявляет — uint8* P010Destination = DecodedP010Buffer->GetData();
531   Цикл — for(int32 i=0; i<ib.np; ++i)
533     Записывает в ib.aw[i] значение Align(ib.w[i], OAPV_MB_W)
534     Записывает в ib.ah[i] значение Align(ib.h[i], OAPV_MB_H)
535     Записывает в ib.s[i] значение ib.aw[i] * bd
536     Записывает в ib.e[i] значение ib.ah[i]
537     Записывает в ib.bsize[i] значение ib.s[i] * ib.e[i]
538     Записывает в ib.a[i] значение ib.baddr[i] = P010Destination
539     Обновляет P010Destination операцией += с ib.bsize[i]
541   Записывает в ib.cs значение ColorSpace
542   Записывает в of->imgb значение &ib
543   Если (!of->imgb)
545     Вызывает PostError(0, TEXT("APV decoding failed, out of memory"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
546     Возвращает IElectraDecoder::EDecoderError::Error
549   Объявляет — oapv_bitb_t InputBS;
550   Вызывает FMemory::Memzero(InputBS)
553   Объявляет — uint8* TempAU = nullptr;
554   Объявляет — bool bHaveMagic = FramePBUs[0].PBUOffset >= 4 && *reinterpret_cast<const uint32*>(reinterpret_cast<const uint8*>(InInputAccessUnit.Data) + FramePBUs[0].PBUOffset - 4) == MP4Utilities::EndianSwap((uint32)0x61507631U);
555   Если (!bHaveMagic)
557     Записывает в TempAU значение reinterpret_cast<uint8*>(FMemory::Malloc(FramePBUs[0].PBUSize + 4))
558     Если (!TempAU)
560       Вызывает PostError(0, TEXT("APV decoding failed, out of memory"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
561       Возвращает IElectraDecoder::EDecoderError::Error
563     Вызывает FMemory::Memcpy(TempAU + 4, reinterpret_cast<const uint8*>(InInputAccessUnit.Data) + FramePBUs[0].PBUOffset, FramePBUs[0].PBUSize)
564     Записывает в *reinterpret_cast<uint32*>(TempAU) значение MP4Utilities::EndianSwap((uint32)0x61507631U)
565     Записывает в InputBS.addr значение TempAU
566     Записывает в InputBS.ssize значение FramePBUs[0].PBUSize + 4
568   Иначе
568     Если (FramePBUs[0].PBUOffset >= 4)
570       Записывает в InputBS.addr значение (void*)(reinterpret_cast<const uint8*>(InInputAccessUnit.Data) + FramePBUs[0].PBUOffset - 4)
571       Записывает в InputBS.ssize значение FramePBUs[0].PBUSize + 4
573     Иначе
575       Вызывает PostError(0, TEXT("Failed to decode APV. Malformed PBU?"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
576       Возвращает IElectraDecoder::EDecoderError::Error
579   Объявляет — oapvd_stat_t Stats;
580   Вызывает FMemory::Memzero(Stats)
581   Объявляет — int Result = oapvd_decode(DecoderInstance, &InputBS, &OutFrames, DecoderMetaInstance, &Stats);
582   Если (TempAU)
584     Вызывает FMemory::Free(TempAU)
585     Записывает в TempAU значение nullptr
588   Если (OAPV_FAILED(Result))
590     Вызывает PostError(Result, TEXT("APV decoding failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
591     Возвращает IElectraDecoder::EDecoderError::Error
595   Объявляет — int num_plds = 0;
596   Записывает в Result значение oapvm_get_all(DecoderMetaInstance, nullptr, &num_plds)
597   Если (OAPV_FAILED(Result))
599     Вызывает PostError(Result, TEXT("APV decoding failed to get metadata"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
600     Возвращает IElectraDecoder::EDecoderError::Error
602   Иначе
602     Если (num_plds > 0)
604       Объявляет — oapvm_payload_t *pld = new oapvm_payload_t[num_plds];
605       Записывает в Result значение oapvm_get_all(DecoderMetaInstance, pld, &num_plds)
606       Если (OAPV_FAILED(Result))
608         Операция — delete [] pld
609         Записывает в pld значение nullptr
610         Вызывает PostError(Result, TEXT("APV decoding failed to get metadata"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
611         Возвращает IElectraDecoder::EDecoderError::Error
613       Иначе
616       Если (pld)
618         Операция — delete [] pld
622   Объявляет — int32 DisplayWidth = (int32)FrameInfo.FrameWidth;
623   Объявляет — int32 DisplayHeight = (int32)FrameInfo.FrameHeight;
625   Объявляет — TSharedPtr<FVideoDecoderOutputAPVElectra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputAPVElectra>();
626   Записывает в NewOutput->PTS значение InInputAccessUnit.PTS
627   Записывает в NewOutput->UserValue значение InInputAccessUnit.UserValue
629   Записывает в NewOutput->DecodedWidth значение OutputW
630   Записывает в NewOutput->DecodedHeight значение OutputH * 3/2
631   Записывает в NewOutput->Width значение DisplayWidth
632   Записывает в NewOutput->Height значение DisplayHeight
634   Записывает в NewOutput->Crop.Right значение OutputW - DisplayWidth
635   Записывает в NewOutput->Crop.Bottom значение OutputH - DisplayHeight
637   Если (AspectW && AspectH)
639     Записывает в NewOutput->AspectW значение AspectW
640     Записывает в NewOutput->AspectH значение AspectH
643   Записывает в NewOutput->NumBits значение 10
646   Объявляет — uint8* const UVPlane = DecodedP010Buffer->GetData() + OutputW * OutputH * 2;
647   Цикл — for(int32 v=1; v<OutputH / 2; ++v)
649     Объявляет — const uint8* SrcUV = UVPlane + v * 2 * OutputW * sizeof(uint16);
650     Объявляет — uint8* DstUV = UVPlane + v * OutputW * sizeof(uint16);
651     Вызывает FMemory::Memcpy(DstUV, SrcUV, OutputW * sizeof(uint16))
654   Записывает в NewOutput->NumBuffers значение 1
655   Записывает в NewOutput->Buffers[0].Buffer значение MoveTemp(DecodedP010Buffer)
656   Записывает в NewOutput->Buffers[0].BufferFormat значение EPixelFormat::PF_P010
657   Записывает в NewOutput->Buffers[0].BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
658   Записывает в NewOutput->Buffers[0].Pitch значение OutputW * sizeof(uint16)
660   Записывает в NewOutput->Codec4CC значение InitialCodecFormat.FourCC
661   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("apv")))
662   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec_4cc"), FVariant(InitialCodecFormat.FourCC))
664   Записывает в CurrentOutput значение MoveTemp(NewOutput)
666 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-423674"></a>

## FVideoDecoderAPVElectra::SendEndOfData

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 669 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAPVElectra::SendEndOfData()
```

AST · строки 669–683

```
672 Если (LastError.IsSet())
674   Возвращает IElectraDecoder::EDecoderError::Error
677 Если (bFlushPending)
679   Возвращает IElectraDecoder::EDecoderError::EndOfData
681 Записывает в bFlushPending значение true
682 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-423675"></a>

## FVideoDecoderAPVElectra::Flush

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 685 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAPVElectra::Flush()
```

AST · строки 685–694

```
688 Если (LastError.IsSet())
690   Возвращает IElectraDecoder::EDecoderError::Error
692 Вызывает ResetToCleanStart()
693 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-423676"></a>

## FVideoDecoderAPVElectra::HaveOutput

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 696 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderAPVElectra::HaveOutput()
```

AST · строки 696–715

```
699 Если (LastError.IsSet())
701   Возвращает IElectraDecoder::EOutputStatus::Error
704 Если (CurrentOutput.IsValid())
706   Возвращает IElectraDecoder::EOutputStatus::Available
709 Если (bFlushPending)
711   Записывает в bFlushPending значение false
712   Возвращает IElectraDecoder::EOutputStatus::EndOfData
714 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-423677"></a>

## FVideoDecoderAPVElectra::GetOutput

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 717 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderAPVElectra::GetOutput()
```

AST · строки 717–722

```
719 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
720 Вызывает CurrentOutput.Reset()
721 Возвращает Out
```

<a id="sym-423678"></a>

## FVideoDecoderAPVElectra::CreateDecoder

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 724 · function

```
int32 FVideoDecoderAPVElectra::CreateDecoder()
```

AST · строки 724–737

```
726 Объявляет — oapvd_cdesc_t DecoderDescriptor;
727 Записывает в DecoderDescriptor.threads значение 16
728 Объявляет — int Result = 0;
729 Записывает в DecoderInstance значение oapvd_create(&DecoderDescriptor, &Result)
730 Если (!DecoderInstance)
732   Возвращает Result
734 Записывает в Result значение 0
735 Записывает в DecoderMetaInstance значение oapvm_create(&Result)
736 Возвращает Result
```

<a id="sym-423679"></a>

## FVideoDecoderAPVElectra::DestroyDecoder

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.cpp, строка 739 · function

```
void FVideoDecoderAPVElectra::DestroyDecoder()
```

AST · строки 739–751

```
741 Если (DecoderMetaInstance)
743   Вызывает oapvm_delete(DecoderMetaInstance)
744   Записывает в DecoderMetaInstance значение nullptr
746 Если (DecoderInstance)
748   Вызывает oapvd_delete(DecoderInstance)
749   Записывает в DecoderInstance значение nullptr
```

<a id="sym-423680"></a>

## FElectraMediaAPVDecoder::Startup

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.h, строка 9 · prototype

```
void FElectraMediaAPVDecoder::Startup()
```

[Разбор связанной реализации](symbols-0424.md#sym-423663)

<a id="sym-423681"></a>

## FElectraMediaAPVDecoder::Shutdown

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoder/ElectraMediaAPVDecoder.h, строка 10 · prototype

```
void FElectraMediaAPVDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0424.md#sym-423664)

<a id="sym-423682"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoderElectraModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogAPVElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-423683"></a>

## FAPVElectraDecoderModule::StartupModule

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoderElectraModule.cpp, строка 14 · function

```
void FAPVElectraDecoderModule::StartupModule()
```

Передаёт управление FElectraMediaAPVDecoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FElectraMediaAPVDecoder::Startup()
```

<a id="sym-423684"></a>

## FAPVElectraDecoderModule::ShutdownModule

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoderElectraModule.cpp, строка 19 · function

```
void FAPVElectraDecoderModule::ShutdownModule()
```

Передаёт управление FElectraMediaAPVDecoder::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FElectraMediaAPVDecoder::Shutdown()
```

<a id="sym-423685"></a>

## FAPVElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoderElectraModule.cpp, строка 24 · function

```
bool FAPVElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-423686"></a>

## IMPLEMENT_MODULE

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoderElectraModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FAPVElectraDecoderModule,APVDecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-423687"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/APVDecoderElectra/Source/APVDecoderElectra/Private/APVDecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAPVElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-423688"></a>

## FVideoDecoderOutputAV1Electra::~FVideoDecoderOutputAV1Electra

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 66 · function

```
FVideoDecoderOutputAV1Electra::~FVideoDecoderOutputAV1Electra()
```

AST · строки 66–67

```
67 Пустое тело функции.
```

<a id="sym-423689"></a>

## FVideoDecoderOutputAV1Electra::GetPTS

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 69 · function

```
FTimespan FVideoDecoderOutputAV1Electra::GetPTS() const
```

AST · строки 69–70

```
70 Возвращает PTS
```

<a id="sym-423690"></a>

## FVideoDecoderOutputAV1Electra::GetUserValue

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 71 · function

```
uint64 FVideoDecoderOutputAV1Electra::GetUserValue() const
```

AST · строки 71–72

```
72 Возвращает UserValue
```

<a id="sym-423691"></a>

## FVideoDecoderOutputAV1Electra::GetOutputType

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 74 · function

```
EOutputType FVideoDecoderOutputAV1Electra::GetOutputType() const
```

AST · строки 74–75

```
75 Возвращает EOutputType::Output
```

<a id="sym-423692"></a>

## FVideoDecoderOutputAV1Electra::GetWidth

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 76 · function

```
int32 FVideoDecoderOutputAV1Electra::GetWidth() const
```

AST · строки 76–77

```
77 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-423693"></a>

## FVideoDecoderOutputAV1Electra::GetHeight

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 78 · function

```
int32 FVideoDecoderOutputAV1Electra::GetHeight() const
```

AST · строки 78–79

```
79 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-423694"></a>

## FVideoDecoderOutputAV1Electra::GetDecodedWidth

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 80 · function

```
int32 FVideoDecoderOutputAV1Electra::GetDecodedWidth() const
```

AST · строки 80–81

```
81 Возвращает DecodedWidth
```

<a id="sym-423695"></a>

## FVideoDecoderOutputAV1Electra::GetDecodedHeight

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 82 · function

```
int32 FVideoDecoderOutputAV1Electra::GetDecodedHeight() const
```

AST · строки 82–83

```
83 Возвращает DecodedHeight
```

<a id="sym-423696"></a>

## FVideoDecoderOutputAV1Electra::GetCropValues

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 84 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputAV1Electra::GetCropValues() const
```

AST · строки 84–85

```
85 Возвращает Crop
```

<a id="sym-423697"></a>

## FVideoDecoderOutputAV1Electra::GetAspectRatioW

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 86 · function

```
int32 FVideoDecoderOutputAV1Electra::GetAspectRatioW() const
```

AST · строки 86–87

```
87 Возвращает AspectW
```

<a id="sym-423698"></a>

## FVideoDecoderOutputAV1Electra::GetAspectRatioH

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 88 · function

```
int32 FVideoDecoderOutputAV1Electra::GetAspectRatioH() const
```

AST · строки 88–89

```
89 Возвращает AspectH
```

<a id="sym-423699"></a>

## FVideoDecoderOutputAV1Electra::GetFrameRateNumerator

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 90 · function

```
int32 FVideoDecoderOutputAV1Electra::GetFrameRateNumerator() const
```

AST · строки 90–91

```
91 Возвращает FrameRateN
```

<a id="sym-423700"></a>

## FVideoDecoderOutputAV1Electra::GetFrameRateDenominator

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 92 · function

```
int32 FVideoDecoderOutputAV1Electra::GetFrameRateDenominator() const
```

AST · строки 92–93

```
93 Возвращает FrameRateD
```

<a id="sym-423701"></a>

## FVideoDecoderOutputAV1Electra::GetNumberOfBits

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 94 · function

```
int32 FVideoDecoderOutputAV1Electra::GetNumberOfBits() const
```

AST · строки 94–95

```
95 Возвращает NumBits
```

<a id="sym-423702"></a>

## FVideoDecoderOutputAV1Electra::GetExtraValues

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 96 · function

```
void FVideoDecoderOutputAV1Electra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–97

```
97 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-423703"></a>

## FVideoDecoderOutputAV1Electra::GetPlatformOutputHandle

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 98 · function

```
void * FVideoDecoderOutputAV1Electra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 98–105

```
100 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
102   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputAV1Electra*>(this))
104 Возвращает nullptr
```

<a id="sym-423704"></a>

## FVideoDecoderOutputAV1Electra::CopyPlatformImage

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 106 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputAV1Electra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 106–107

```
107 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-423705"></a>

## FVideoDecoderOutputAV1Electra::GetCodec4CC

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 110 · function

```
uint32 FVideoDecoderOutputAV1Electra::GetCodec4CC() const
```

AST · строки 110–111

```
111 Возвращает Codec4CC
```

<a id="sym-423706"></a>

## FVideoDecoderOutputAV1Electra::GetNumberOfBuffers

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 112 · function

```
int32 FVideoDecoderOutputAV1Electra::GetNumberOfBuffers() const
```

AST · строки 112–115

```
114 Возвращает NumBuffers
```

<a id="sym-423707"></a>

## FVideoDecoderOutputAV1Electra::GetBufferDataByIndex

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 116 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputAV1Electra::GetBufferDataByIndex(int32 InBufferIndex) const
```

AST · строки 116–123

```
118 Если (InBufferIndex == 0)
120   Возвращает ColorBuffer
122 Возвращает nullptr
```

<a id="sym-423708"></a>

## FVideoDecoderOutputAV1Electra::GetBufferTextureByIndex

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 124 · function

```
void * FVideoDecoderOutputAV1Electra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 124–133

```
126 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
127   Если (InBufferIndex == 0)
129     Возвращает GPUBuffer.Resource.GetReference()
132 Возвращает nullptr
```

<a id="sym-423709"></a>

## FVideoDecoderOutputAV1Electra::GetBufferTextureSyncByIndex

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 134 · function

```
bool FVideoDecoderOutputAV1Electra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

AST · строки 134–144

```
136 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
137   Если (InBufferIndex == 0)
139     Записывает в SyncObject значение { GPUBuffer.Fence.GetReference(), GPUBuffer.FenceValue }
140     Возвращает true
143 Возвращает false
```

<a id="sym-423710"></a>

## FVideoDecoderOutputAV1Electra::GetBufferFormatByIndex

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 145 · function

```
EPixelFormat FVideoDecoderOutputAV1Electra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 145–152

```
147 Если (InBufferIndex == 0)
149   Возвращает ColorBufferFormat
151 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-423711"></a>

## FVideoDecoderOutputAV1Electra::GetBufferEncodingByIndex

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 153 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputAV1Electra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 153–160

```
155 Если (InBufferIndex == 0)
157   Возвращает ColorBufferEncoding
159 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-423712"></a>

## FVideoDecoderOutputAV1Electra::GetBufferPitchByIndex

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 161 · function

```
int32 FVideoDecoderOutputAV1Electra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 161–168

```
163 Если (InBufferIndex == 0)
165   Возвращает ColorPitch
167 Возвращает 0
```

<a id="sym-423713"></a>

## FVideoDecoderAV1Electra::GetConfigurationOptions

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 201 · function

```
void FVideoDecoderAV1Electra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 201–205

```
203 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
204 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
```

<a id="sym-423714"></a>

## FVideoDecoderAV1Electra::FVideoDecoderAV1Electra

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 207 · prototype

```
FVideoDecoderAV1Electra::FVideoDecoderAV1Electra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0424.md#sym-423751)

<a id="sym-423715"></a>

## FVideoDecoderAV1Electra::~FVideoDecoderAV1Electra

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 208 · prototype

```
FVideoDecoderAV1Electra::~FVideoDecoderAV1Electra()
```

[Разбор связанной реализации](symbols-0424.md#sym-423752)

<a id="sym-423716"></a>

## FVideoDecoderAV1Electra::GetType

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 210 · function

```
IElectraDecoder::EType FVideoDecoderAV1Electra::GetType() const
```

AST · строки 210–211

```
211 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-423717"></a>

## FVideoDecoderAV1Electra::GetFeatures

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 213 · prototype

```
void FVideoDecoderAV1Electra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423753)

<a id="sym-423718"></a>

## FVideoDecoderAV1Electra::GetError

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 215 · prototype

```
FError FVideoDecoderAV1Electra::GetError() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423754)

<a id="sym-423719"></a>

## FVideoDecoderAV1Electra::Close

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 217 · prototype

```
void FVideoDecoderAV1Electra::Close()
```

[Разбор связанной реализации](symbols-0424.md#sym-423756)

<a id="sym-423720"></a>

## FVideoDecoderAV1Electra::IsCompatibleWith

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 218 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderAV1Electra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0424.md#sym-423757)

<a id="sym-423721"></a>

## FVideoDecoderAV1Electra::ResetToCleanStart

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 219 · prototype

```
bool FVideoDecoderAV1Electra::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0424.md#sym-423758)

<a id="sym-423722"></a>

## FVideoDecoderAV1Electra::DecodeAccessUnit

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 221 · prototype

```
EDecoderError FVideoDecoderAV1Electra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0424.md#sym-423759)

<a id="sym-423723"></a>

## FVideoDecoderAV1Electra::SendEndOfData

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 222 · prototype

```
EDecoderError FVideoDecoderAV1Electra::SendEndOfData()
```

[Разбор связанной реализации](symbols-0424.md#sym-423761)

<a id="sym-423724"></a>

## FVideoDecoderAV1Electra::Flush

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 223 · prototype

```
EDecoderError FVideoDecoderAV1Electra::Flush()
```

[Разбор связанной реализации](symbols-0424.md#sym-423762)

<a id="sym-423725"></a>

## FVideoDecoderAV1Electra::HaveOutput

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 224 · prototype

```
EOutputStatus FVideoDecoderAV1Electra::HaveOutput()
```

[Разбор связанной реализации](symbols-0424.md#sym-423763)

<a id="sym-423726"></a>

## FVideoDecoderAV1Electra::GetOutput

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 225 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderAV1Electra::GetOutput()
```

[Разбор связанной реализации](symbols-0424.md#sym-423764)

<a id="sym-423727"></a>

## FVideoDecoderAV1Electra::CreateBitstreamProcessor

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 227 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderAV1Electra::CreateBitstreamProcessor()
```

AST · строки 227–232

```
229 Объявляет — TMap<FString, FVariant> DecoderFeatures;
230 Вызывает GetFeatures(DecoderFeatures)
231 Возвращает FElectraDecoderBitstreamProcessorAV1::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-423728"></a>

## FVideoDecoderAV1Electra::Suspend

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 234 · function

```
void FVideoDecoderAV1Electra::Suspend()
```

AST · строки 234–235

```
235 Пустое тело функции.
```

<a id="sym-423729"></a>

## FVideoDecoderAV1Electra::Resume

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 236 · function

```
void FVideoDecoderAV1Electra::Resume()
```

AST · строки 236–237

```
237 Пустое тело функции.
```

<a id="sym-423730"></a>

## FVideoDecoderAV1Electra::FDecoderInput::~FDecoderInput

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 242 · function

```
FVideoDecoderAV1Electra::FDecoderInput::~FDecoderInput()
```

Передаёт управление FMemory::Free с аргументами InputDataCopy. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает FMemory::Free(InputDataCopy)
```

<a id="sym-423731"></a>

## FVideoDecoderAV1Electra::Make4CC

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 258 · function

```
uint32 FVideoDecoderAV1Electra::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 258–261

```
260 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-423732"></a>

## FVideoDecoderAV1Electra::PostError

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 263 · prototype

```
bool FVideoDecoderAV1Electra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0424.md#sym-423755)

<a id="sym-423733"></a>

## FVideoDecoderAV1Electra::InternalDecoderCreate

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 265 · prototype

```
bool FVideoDecoderAV1Electra::InternalDecoderCreate(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0424.md#sym-423765)

<a id="sym-423734"></a>

## FVideoDecoderAV1Electra::InternalDecoderDestroy

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 266 · prototype

```
void FVideoDecoderAV1Electra::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0424.md#sym-423766)

<a id="sym-423735"></a>

## FVideoDecoderAV1Electra::DecodeNextPending

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 268 · prototype

```
IElectraDecoder::EDecoderError FVideoDecoderAV1Electra::DecodeNextPending()
```

[Разбор связанной реализации](symbols-0424.md#sym-423760)

<a id="sym-423736"></a>

## FVideoDecoderAV1Electra::ConvertDecoderOutput

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 276 · prototype

```
EConvertResult FVideoDecoderAV1Electra::ConvertDecoderOutput(Dav1dPicture * InDecodedImage)
```

[Разбор связанной реализации](symbols-0424.md#sym-423767)

<a id="sym-423737"></a>

## FVideoDecoderAV1Electra::ConvertDecodedImageToNV12orP010

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 277 · prototype

```
bool FVideoDecoderAV1Electra::ConvertDecodedImageToNV12orP010(FVideoDecoderOutputAV1Electra * InNewOutput,const Dav1dPicture * InDecodedImage,void * PlatformDevice,int32 PlatformDeviceVersion) const
```

[Разбор связанной реализации](symbols-0424.md#sym-423768)

<a id="sym-423738"></a>

## FAV1VideoDecoderElectraFactory::~FAV1VideoDecoderElectraFactory

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 311 · function

```
FAV1VideoDecoderElectraFactory::~FAV1VideoDecoderElectraFactory()
```

AST · строки 311–312

```
312 Пустое тело функции.
```

<a id="sym-423739"></a>

## FAV1VideoDecoderElectraFactory::FAV1VideoDecoderElectraFactory

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 314 · function

```
FAV1VideoDecoderElectraFactory::FAV1VideoDecoderElectraFactory()
```

AST · строки 314–317

```
316 Записывает в LibVersion значение ANSI_TO_TCHAR(dav1d_version())
```

<a id="sym-423740"></a>

## FAV1VideoDecoderElectraFactory::GetListOfFactories

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 319 · function

```
void FAV1VideoDecoderElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 319–322

```
321 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-423741"></a>

## FAV1VideoDecoderElectraFactory::GetConfigurationOptions

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 324 · function

```
void FAV1VideoDecoderElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderAV1Electra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает FVideoDecoderAV1Electra::GetConfigurationOptions(OutOptions)
```

<a id="sym-423742"></a>

## FAV1VideoDecoderElectraFactory::SupportsDecoding

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 329 · function

```
int32 FAV1VideoDecoderElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 329–341

```
331 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
333   Возвращает 0
335 Объявляет — const Electra::FCodecTypeFormat::FVideo& vi = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
336 Если (InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('a','v','0','1'))
338   Возвращает vi.BitDepth == 8 || vi.BitDepth == 10 || vi.BitDepth == 12 ? 1 : 0
340 Возвращает 0
```

<a id="sym-423743"></a>

## FAV1VideoDecoderElectraFactory::CreateDecoder

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 343 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FAV1VideoDecoderElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 343–346

```
345 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderAV1Electra, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-423744"></a>

## FAV1VideoDecoderElectraFactory::GetProviderInformation

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 349 · function

```
const IProviderInformation & FAV1VideoDecoderElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 349–350

```
350 Возвращает *this
```

<a id="sym-423745"></a>

## FAV1VideoDecoderElectraFactory::GetName

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 351 · function

```
FString FAV1VideoDecoderElectraFactory::GetName() const
```

AST · строки 351–352

```
352 Возвращает FString(TEXT("libdav1d"))
```

<a id="sym-423746"></a>

## FAV1VideoDecoderElectraFactory::GetVersion

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 353 · function

```
FString FAV1VideoDecoderElectraFactory::GetVersion() const
```

AST · строки 353–354

```
354 Возвращает LibVersion
```

<a id="sym-423747"></a>

## FAV1VideoDecoderElectraFactory::GetImplementation

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 355 · function

```
FString FAV1VideoDecoderElectraFactory::GetImplementation() const
```

AST · строки 355–356

```
356 Возвращает (FString())
```

<a id="sym-423748"></a>

## FAV1VideoDecoderElectraFactory::GetVendor

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 357 · function

```
FString FAV1VideoDecoderElectraFactory::GetVendor() const
```

AST · строки 357–358

```
358 Возвращает (FString())
```

<a id="sym-423749"></a>

## FElectraMediaAV1Decoder::Startup

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 371 · function

```
void FElectraMediaAV1Decoder::Startup()
```

AST · строки 371–383

```
373 Ветка препроцессора — #if WITH_LIBDAV1D_AV1_DECODER
375   Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
378   Вызывает check(!FAV1VideoDecoderElectraFactory::Self.IsValid())
379   Записывает в FAV1VideoDecoderElectraFactory::Self значение MakeShared<FAV1VideoDecoderElectraFactory, ESPMode::ThreadSafe>()
381   Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FAV1VideoDecoderElectraFactory::Self.Get())
```

<a id="sym-423750"></a>

## FElectraMediaAV1Decoder::Shutdown

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 385 · function

```
void FElectraMediaAV1Decoder::Shutdown()
```

AST · строки 385–391

```
387 Ветка препроцессора — #if WITH_LIBDAV1D_AV1_DECODER
388   Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FAV1VideoDecoderElectraFactory::Self.Get())
389   Вызывает FAV1VideoDecoderElectraFactory::Self.Reset()
```

<a id="sym-423751"></a>

## FVideoDecoderAV1Electra::FVideoDecoderAV1Electra

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 398 · function

```
FVideoDecoderAV1Electra::FVideoDecoderAV1Electra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 398–410

```
399 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
402 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(InitialCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
404 Записывает в MaxWidth значение (uint32)Align(ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_width"), 1920), 2)
405 Записывает в MaxHeight значение (uint32)Align(ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_height"), 1080), 2)
406 Записывает в MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), 5)
407 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
408   Обновляет MaxOutputBuffers операцией += с kElectraDecoderPipelineExtraFrames
```

<a id="sym-423752"></a>

## FVideoDecoderAV1Electra::~FVideoDecoderAV1Electra

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 412 · function

```
FVideoDecoderAV1Electra::~FVideoDecoderAV1Electra()
```

AST · строки 412–418

```
415 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
417 Вызывает Close()
```

<a id="sym-423753"></a>

## FVideoDecoderAV1Electra::GetFeatures

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 420 · function

```
void FVideoDecoderAV1Electra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-423754"></a>

## FVideoDecoderAV1Electra::GetError

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 425 · function

```
IElectraDecoder::FError FVideoDecoderAV1Electra::GetError() const
```

AST · строки 425–428

```
427 Возвращает LastError
```

<a id="sym-423755"></a>

## FVideoDecoderAV1Electra::PostError

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 430 · function

```
bool FVideoDecoderAV1Electra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 430–436

```
432 Записывает в LastError.Code значение Code
433 Записывает в LastError.SdkCode значение ApiReturnValue
434 Записывает в LastError.Message значение MoveTemp(Message)
435 Возвращает false
```

<a id="sym-423756"></a>

## FVideoDecoderAV1Electra::Close

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 438 · function

```
void FVideoDecoderAV1Electra::Close()
```

AST · строки 438–443

```
440 Вызывает ResetToCleanStart()
442 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-423757"></a>

## FVideoDecoderAV1Electra::IsCompatibleWith

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 445 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderAV1Electra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 445–452

```
447 Если (!Decoder.Handle)
449   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
451 Возвращает IElectraDecoder::ECSDCompatibility::Drain
```

<a id="sym-423758"></a>

## FVideoDecoderAV1Electra::ResetToCleanStart

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 454 · function

```
bool FVideoDecoderAV1Electra::ResetToCleanStart()
```

AST · строки 454–464

```
456 Вызывает InternalDecoderDestroy()
458 Вызывает PendingDecoderInput.Empty()
459 Вызывает InDecoderInput.Empty()
460 Вызывает CurrentOutput.Reset()
461 Записывает в DecodeState значение EDecodeState::Decoding
463 Возвращает !LastError.IsSet()
```

<a id="sym-423759"></a>

## FVideoDecoderAV1Electra::DecodeAccessUnit

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 466 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAV1Electra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 466–525

```
469 Если (LastError.IsSet())
471   Возвращает IElectraDecoder::EDecoderError::Error
475 Если (DecodeState == EDecodeState::Draining)
477   Возвращает IElectraDecoder::EDecoderError::EndOfData
481 Если (!PendingDecoderInput.IsEmpty())
483   Возвращает IElectraDecoder::EDecoderError::NoBuffer
488 Если (CurrentOutput.IsValid())
490   Возвращает IElectraDecoder::EDecoderError::NoBuffer
493 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
495   Если (D3D12ResourcePool.IsValid() && !D3D12ResourcePool->BufferAvailable())
497     Возвращает IElectraDecoder::EDecoderError::NoBuffer
502 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
505 Если (!Decoder.Handle && !InternalDecoderCreate(InInputAccessUnit, InAdditionalOptions))
507   Возвращает IElectraDecoder::EDecoderError::Error
511 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
513   Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
514   Записывает в In->AdditionalOptions значение InAdditionalOptions
515   Записывает в In->AccessUnit значение InInputAccessUnit
516   Записывает в In->InputDataSize значение InInputAccessUnit.DataSize
517   Записывает в In->InputDataCopy значение (uint8*)FMemory::Malloc(InInputAccessUnit.DataSize)
518   Вызывает FMemory::Memcpy(In->InputDataCopy, InInputAccessUnit.Data, InInputAccessUnit.DataSize)
519   Записывает в In->AccessUnit.Data значение nullptr
520   Записывает в In->AccessUnit.DataSize значение 0
521   Вызывает PendingDecoderInput.Enqueue(MoveTemp(In))
522   Возвращает DecodeNextPending()
524 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-423760"></a>

## FVideoDecoderAV1Electra::DecodeNextPending

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 527 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAV1Electra::DecodeNextPending()
```

AST · строки 527–582

```
529 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
530 Если (!PendingDecoderInput.Dequeue(In))
532   Возвращает IElectraDecoder::EDecoderError::None
536 Объявляет — Dav1dData DecData;
537 Вызывает FMemory::Memzero(DecData)
538 Записывает в DecData.data значение In->InputDataCopy
539 Записывает в DecData.sz значение In->InputDataSize
540 Записывает в DecData.m.user_data.data значение reinterpret_cast<const uint8_t *>(In.Get())
541 Объявляет — int32 Result = dav1d_send_data(Decoder.Handle, &DecData);
543 Если (Result == DAV1D_ERR(EAGAIN))
545   Возвращает IElectraDecoder::EDecoderError::NoBuffer
547 Иначе
547   Если (Result != 0)
549     Вызывает PostError(Result, TEXT("Failed to decode video decoder input"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
550     Возвращает IElectraDecoder::EDecoderError::Error
554 Вызывает InDecoderInput.Emplace(MoveTemp(In))
557 Объявляет — Dav1dPicture OutPic;
558 Вызывает FMemory::Memzero(OutPic)
559 Записывает в Result значение dav1d_get_picture(Decoder.Handle, &OutPic)
561 Если (Result == 0)
563   Объявляет — EConvertResult ConvResult = ConvertDecoderOutput(&OutPic);
565   Вызывает dav1d_picture_unref(&OutPic)
566   Если (ConvResult == EConvertResult::Failure)
568     Возвращает IElectraDecoder::EDecoderError::Error
570   Возвращает IElectraDecoder::EDecoderError::None
572 Иначе
572   Если (Result == DAV1D_ERR(EAGAIN))
575     Возвращает IElectraDecoder::EDecoderError::None
577   Иначе
579     Вызывает PostError(Result, TEXT("Failed to decode video decoder input"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
580     Возвращает IElectraDecoder::EDecoderError::Error
```

<a id="sym-423761"></a>

## FVideoDecoderAV1Electra::SendEndOfData

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 584 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAV1Electra::SendEndOfData()
```

AST · строки 584–604

```
587 Если (LastError.IsSet())
589   Возвращает IElectraDecoder::EDecoderError::Error
593 Если (DecodeState == EDecodeState::Draining)
595   Возвращает IElectraDecoder::EDecoderError::EndOfData
599 Если (Decoder.Handle)
601   Записывает в DecodeState значение EDecodeState::Draining
603 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-423762"></a>

## FVideoDecoderAV1Electra::Flush

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 606 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAV1Electra::Flush()
```

AST · строки 606–622

```
609 Если (LastError.IsSet())
611   Возвращает IElectraDecoder::EDecoderError::Error
613 Если (Decoder.Handle)
615   Вызывает InternalDecoderDestroy()
616   Записывает в DecodeState значение EDecodeState::Decoding
617   Вызывает PendingDecoderInput.Empty()
618   Вызывает InDecoderInput.Empty()
619   Вызывает CurrentOutput.Reset()
621 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-423763"></a>

## FVideoDecoderAV1Electra::HaveOutput

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 624 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderAV1Electra::HaveOutput()
```

AST · строки 624–696

```
627 Если (LastError.IsSet())
629   Возвращает IElectraDecoder::EOutputStatus::Error
632 Если (CurrentOutput.IsValid())
634   Возвращает IElectraDecoder::EOutputStatus::Available
638 Если (Decoder.Handle)
640   Объявляет — Dav1dPicture OutPic;
641   Вызывает FMemory::Memzero(OutPic)
642   Объявляет — int32 Result = dav1d_get_picture(Decoder.Handle, &OutPic);
644   Если (Result == 0)
646     Объявляет — EConvertResult ConvResult = ConvertDecoderOutput(&OutPic);
648     Вызывает dav1d_picture_unref(&OutPic)
649     Если (ConvResult == EConvertResult::Failure)
651       Возвращает IElectraDecoder::EOutputStatus::Error
653     Иначе
653       Если (ConvResult == EConvertResult::Success && CurrentOutput.IsValid())
655         Возвращает IElectraDecoder::EOutputStatus::Available
659   Иначе
659     Если (DecodeState == EDecodeState::Draining && Result == DAV1D_ERR(EAGAIN))
661       Записывает в DecodeState значение EDecodeState::Decoding
662       Вызывает PendingDecoderInput.Empty()
663       Вызывает InDecoderInput.Empty()
664       Возвращает IElectraDecoder::EOutputStatus::EndOfData
669 Если (Decoder.Handle && !PendingDecoderInput.IsEmpty())
671   Выбор ветви — switch(DecodeNextPending())
673     Ветка IElectraDecoder::EDecoderError::NoBuffer
675       Возвращает IElectraDecoder::EOutputStatus::TryAgainLater
677     Ветка IElectraDecoder::EDecoderError::None
679       Если (CurrentOutput.IsValid())
681         Возвращает IElectraDecoder::EOutputStatus::Available
683       Выходит из ближайшего цикла или switch — break;
685     Ветка IElectraDecoder::EDecoderError::Error
687       Возвращает IElectraDecoder::EOutputStatus::Error
689     Ветка default
691       Выходит из ближайшего цикла или switch — break;
695 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-423764"></a>

## FVideoDecoderAV1Electra::GetOutput

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 698 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderAV1Electra::GetOutput()
```

AST · строки 698–703

```
700 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
701 Вызывает CurrentOutput.Reset()
702 Возвращает Out
```

<a id="sym-423765"></a>

## FVideoDecoderAV1Electra::InternalDecoderCreate

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 705 · function

```
bool FVideoDecoderAV1Electra::InternalDecoderCreate(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 705–716

```
707 Вызывает FMemory::Memzero(Decoder.Settings)
708 Записывает в Decoder.Handle значение nullptr
709 Вызывает dav1d_default_settings(&Decoder.Settings)
710 Объявляет — int32 Result = dav1d_open(&Decoder.Handle, &Decoder.Settings);
711 Если (Result)
713   Возвращает PostError(Result, TEXT("Failed to create decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
715 Возвращает true
```

<a id="sym-423766"></a>

## FVideoDecoderAV1Electra::InternalDecoderDestroy

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 718 · function

```
void FVideoDecoderAV1Electra::InternalDecoderDestroy()
```

AST · строки 718–726

```
720 Если (Decoder.Handle)
722   Вызывает dav1d_flush(Decoder.Handle)
723   Вызывает dav1d_close(&Decoder.Handle)
724   Записывает в Decoder.Handle значение nullptr
```

<a id="sym-423767"></a>

## FVideoDecoderAV1Electra::ConvertDecoderOutput

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 729 · function

```
FVideoDecoderAV1Electra::EConvertResult FVideoDecoderAV1Electra::ConvertDecoderOutput(Dav1dPicture * InDecodedImage)
```

AST · строки 729–799

```
731 Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraDecoder_ConvertOutputDav1d)
734 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
735 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
737   Если (reinterpret_cast<const uint8_t *>(InDecoderInput[nInDec].Get()) == InDecodedImage->m.user_data.data)
739     Записывает в In значение InDecoderInput[nInDec]
740     Вызывает InDecoderInput.RemoveAt(nInDec)
741     Выходит из ближайшего цикла или switch — break;
744 Если (!In.IsValid())
746   Вызывает PostError(0, TEXT("There is no matching decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
747   Возвращает EConvertResult::Failure
750 Объявляет — TSharedPtr<FVideoDecoderOutputAV1Electra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputAV1Electra>();
751 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
752 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
753 Записывает в NewOutput->Width значение InDecodedImage->p.w
754 Записывает в NewOutput->Height значение InDecodedImage->p.h
755 Записывает в NewOutput->NumBits значение InDecodedImage->p.bpc
756 Записывает в NewOutput->AspectW значение 1
757 Записывает в NewOutput->AspectH значение 1
759 Объявляет — void* PlatformDevice = nullptr;
760 Объявляет — int32 PlatformDeviceVersion = 0;
761 Объявляет — bool bUseGPUBuffers = false;
762 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
763   Вызывает FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&PlatformDevice, &PlatformDeviceVersion)
764   Записывает в bUseGPUBuffers значение (PlatformDevice && PlatformDeviceVersion >= 12000)
767 Если (InDecodedImage->p.layout == Dav1dPixelLayout::DAV1D_PIXEL_LAYOUT_I420)
769   Записывает в NewOutput->NumBuffers значение 1
770   Записывает в NewOutput->ColorBufferFormat значение NewOutput->NumBits == 8 ? EPixelFormat::PF_NV12 : EPixelFormat::PF_P010
771   Записывает в NewOutput->ColorBufferEncoding значение EElectraTextureSamplePixelEncoding::Native
772   Записывает в NewOutput->DecodedWidth значение NewOutput->Width
773   Записывает в NewOutput->DecodedHeight значение bUseGPUBuffers ? NewOutput->Height : (NewOutput->Height * 3 / 2)
774   Если (!ConvertDecodedImageToNV12orP010(NewOutput.Get(), InDecodedImage, PlatformDevice, PlatformDeviceVersion))
776     Вызывает PostError(0, FString::Printf(TEXT("Failed to convert decoded image")), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
777     Возвращает EConvertResult::Failure
780   Если (NewOutput->NumBits == 10)
782     Вызывает NewOutput->ExtraValues.Emplace(TEXT("pix_datascale"), FVariant(64.0))
784   Иначе
784     Если (NewOutput->NumBits == 12)
786       Вызывает NewOutput->ExtraValues.Emplace(TEXT("pix_datascale"), FVariant(16.0))
789 Иначе
791   Вызывает PostError(0, FString::Printf(TEXT("Unsupported decoded image format (%d)"), InDecodedImage->p.layout), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
792   Возвращает EConvertResult::Failure
795 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("av1")))
796 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("generic")))
797 Записывает в CurrentOutput значение MoveTemp(NewOutput)
798 Возвращает EConvertResult::Success
```

<a id="sym-423768"></a>

## FVideoDecoderAV1Electra::ConvertDecodedImageToNV12orP010

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.cpp, строка 801 · function

```
bool FVideoDecoderAV1Electra::ConvertDecodedImageToNV12orP010(FVideoDecoderOutputAV1Electra * InNewOutput,const Dav1dPicture * InDecodedImage,void * PlatformDevice,int32 PlatformDeviceVersion) const
```

AST с фрагментами · строки 801–942

```
803 Объявляет — const bool bIsNV12 = InDecodedImage->p.bpc == 8;
805 Объявляет — const int32 w = InDecodedImage->p.w;
806 Объявляет — const int32 h = InDecodedImage->p.h;
807 Объявляет — const int32 aw = Align(w, 2);
808 Объявляет — const int32 ah = Align(h, 2);
810 Объявляет — const uint8* SrcY = (const uint8*)InDecodedImage->data[0];
811 Объявляет — const uint8* SrcU = (const uint8*)InDecodedImage->data[1];
812 Объявляет — const uint8* SrcV = (const uint8*)InDecodedImage->data[2];
813 Объявляет — const int32 PitchY = InDecodedImage->stride[0];
814 Объявляет — const int32 PitchU = InDecodedImage->stride[1];
815 Объявляет — const int32 PitchV = InDecodedImage->stride[1];
816 Если (!SrcY || !SrcU || !SrcV)
818   Возвращает false
821 Объявляет — uint8* DstY = nullptr;
822 Объявляет — uint8* DstUV = nullptr;
823 Объявляет — uint32 DstPitch = 0;
825 Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe>& OutNV12Buffer = InNewOutput->ColorBuffer;
826 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
827   Если (!PlatformDevice || PlatformDeviceVersion < 12000)
830     Объявляет — uint32 Pitch = bIsNV12 ? aw : (aw * 2);
831     Объявляет — int32 AllocSize = Pitch * (ah * 3 / 2);
833     Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
834       Записывает в InNewOutput->GPUBuffer.Resource значение nullptr
835       Записывает в InNewOutput->GPUBuffer.Fence значение nullptr
838     Записывает в OutNV12Buffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
839     Вызывает OutNV12Buffer->AddUninitialized(AllocSize)
840     Записывает в DstY значение OutNV12Buffer->GetData()
841     Записывает в DstUV значение DstY + Pitch * ah
842     Записывает в DstPitch значение Pitch
844   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
845     Операция — else { TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice))
848     Объявляет — HRESULT Result;
849     Объявляет — FString ResultMsg;
851     Вызывает OutNV12Buffer.Reset()
852     Записывает в InNewOutput->GPUBuffer.Resource значение nullptr
855     Если (!D3D12ResourcePool)
857       Записывает в D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers, MaxWidth, MaxHeight * 3 / 2, bIsNV12 ? 1 : 2)
861     Объявляет — uint32 BufferPitch;
862     Если (D3D12ResourcePool->AllocateOutputDataAsBuffer(Result, ResultMsg, InNewOutput->GPUBuffer, BufferPitch))
865       Записывает в InNewOutput->ColorPitch значение BufferPitch
868       Записывает в Result значение InNewOutput->GPUBuffer.Resource->Map(0, nullptr, (void**)&DstY)
869       Если (FAILED(Result))
871         Возвращает false
873       Записывает в DstUV значение DstY + BufferPitch * ah
874       Записывает в DstPitch значение BufferPitch
876     Иначе
878       Возвращает false
880     Фрагмент с неоднозначным синтаксисом — }
883   Записывает в InNewOutput->ColorPitch значение DstPitch
885   Если (bIsNV12)
887     Цикл — for (int32 y = 0; y < h; ++y)
889       Вызывает FMemory::Memcpy(DstY, SrcY, w)
890       Обновляет SrcY операцией += с PitchY
891       Обновляет DstY операцией += с DstPitch
893     Цикл — for (int32 v = 0; v < h / 2; ++v)
895       Объявляет — uint8* DstUVLine = DstUV;
896       Цикл — for (int32 u = 0; u < w / 2; ++u)
898         Записывает в *DstUVLine++ значение SrcU[u]
899         Записывает в *DstUVLine++ значение SrcV[u]
901       Обновляет SrcU операцией += с PitchU
902       Обновляет SrcV операцией += с PitchV
903       Обновляет DstUV операцией += с DstPitch
906   Иначе
910     Цикл — for (int32 y = 0; y < h; ++y)
912       Вызывает FMemory::Memcpy(DstY, SrcY, int64(w) << 1)
913       Обновляет SrcY операцией += с PitchY
914       Обновляет DstY операцией += с DstPitch
916     Цикл — for (int32 v = 0; v < h / 2; ++v)
918       Объявляет — uint16* DstUVLine = (uint16*)DstUV;
919       Объявляет — const uint16* SrcU16 = (const uint16*)SrcU;
920       Объявляет — const uint16* SrcV16 = (const uint16*)SrcV;
921       Цикл — for (int32 u = 0; u < w / 2; ++u)
923         Записывает в *DstUVLine++ значение SrcU16[u]
924         Записывает в *DstUVLine++ значение SrcV16[u]
926       Обновляет SrcU операцией += с PitchU
927       Обновляет SrcV операцией += с PitchV
928       Обновляет DstUV операцией += с DstPitch
932   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
933     Если (InNewOutput->GPUBuffer.Resource.IsValid())
935       Вызывает InNewOutput->GPUBuffer.Resource->Unmap(0, nullptr)
938       Вызывает InNewOutput->GPUBuffer.Fence->Signal(InNewOutput->GPUBuffer.FenceValue)
941   Возвращает true
```

<a id="sym-423769"></a>

## FElectraMediaAV1Decoder::Startup

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.h, строка 11 · prototype

```
void FElectraMediaAV1Decoder::Startup()
```

[Разбор связанной реализации](symbols-0424.md#sym-423749)

<a id="sym-423770"></a>

## FElectraMediaAV1Decoder::Shutdown

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.h, строка 12 · prototype

```
void FElectraMediaAV1Decoder::Shutdown()
```

[Разбор связанной реализации](symbols-0424.md#sym-423750)

<a id="sym-423771"></a>

## FElectraMediaAV1Decoder::CreateFactory

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1Decoder/ElectraMediaAV1Decoder.h, строка 13 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaAV1Decoder::CreateFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-423772"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1DecoderElectraModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogAV1ElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-423773"></a>

## FAV1ElectraDecoderModule::StartupModule

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1DecoderElectraModule.cpp, строка 14 · function

```
void FAV1ElectraDecoderModule::StartupModule()
```

Передаёт управление FElectraMediaAV1Decoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FElectraMediaAV1Decoder::Startup()
```

<a id="sym-423774"></a>

## FAV1ElectraDecoderModule::ShutdownModule

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1DecoderElectraModule.cpp, строка 19 · function

```
void FAV1ElectraDecoderModule::ShutdownModule()
```

Передаёт управление FElectraMediaAV1Decoder::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FElectraMediaAV1Decoder::Shutdown()
```

<a id="sym-423775"></a>

## FAV1ElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1DecoderElectraModule.cpp, строка 24 · function

```
bool FAV1ElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-423776"></a>

## IMPLEMENT_MODULE

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1DecoderElectraModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FAV1ElectraDecoderModule,AV1DecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-423777"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AV1DecoderElectra/Source/AV1DecoderElectra/Private/AV1DecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAV1ElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-423778"></a>

## AJA::FTimecode::FTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 30 · function

```
AJA::FTimecode::FTimecode()
```

AST · строки 30–36

```
31 Инициализирует — : Hours(0) , Minutes(0) , Seconds(0) , Frames(0) , bDropFrame(false)
36 Пустое тело функции.
```

<a id="sym-423779"></a>

## AJA::FTimecode::operator ==

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 38 · function

```
bool AJA::FTimecode::operator ==(const FTimecode & Other) const
```

AST · строки 38–44

```
40 Возвращает Other.Hours == Hours && Other.Minutes == Minutes && Other.Seconds == Seconds && Other.Frames == Frames
```

<a id="sym-423780"></a>

## AJA::s2ws

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 51 · function

```
std::wstring AJA::s2ws(const std::string & str)
```

AST · строки 51–57

```
53 Объявляет — int size_needed = MultiByteToWideChar(CP_UTF8, 0, &str[0], (int)str.size(), NULL, 0) + 1;
54 Объявляет — std::wstring wstrTo(size_needed, 0);
55 Вызывает MultiByteToWideChar(CP_UTF8, 0, &str[0], (int)str.size(), &wstrTo[0], size_needed)
56 Возвращает wstrTo
```

<a id="sym-423781"></a>

## AJA::ws2s

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 60 · function

```
std::string AJA::ws2s(const std::wstring & wstr)
```

AST · строки 60–66

```
62 Объявляет — int size_needed = WideCharToMultiByte(CP_ACP, 0, wstr.c_str(), int(wstr.length() + 1), 0, 0, 0, 0);
63 Объявляет — std::string strTo(size_needed, 0);
64 Вызывает WideCharToMultiByte(CP_ACP, 0, wstr.c_str(), int(wstr.length() + 1), &strTo[0], size_needed, 0, 0)
65 Возвращает strTo
```

<a id="sym-423782"></a>

## AJA::AJADeviceScanner::AJADeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 70 · function

```
AJA::AJADeviceScanner::AJADeviceScanner()
```

AST · строки 70–73

```
72 Записывает в Scanner значение new AJA::Private::DeviceScanner()
```

<a id="sym-423783"></a>

## AJA::AJADeviceScanner::~AJADeviceScanner

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 75 · function

```
AJA::AJADeviceScanner::~AJADeviceScanner()
```

AST · строки 75–78

```
77 Операция — delete Scanner
```

<a id="sym-423784"></a>

## AJA::AJADeviceScanner::GetNumDevices

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 80 · function

```
int32_t AJA::AJADeviceScanner::GetNumDevices() const
```

Возвращает результат Scanner->GetNumDevices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Scanner->GetNumDevices()
```

<a id="sym-423785"></a>

## AJA::AJADeviceScanner::GetDeviceTextId

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 85 · function

```
bool AJA::AJADeviceScanner::GetDeviceTextId(int32_t InDeviceIndex,AJADeviceScanner::FormatedTextType & OutTextId) const
```

Возвращает результат Scanner->GetDeviceTextId с аргументами InDeviceIndex, OutTextId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Scanner->GetDeviceTextId(InDeviceIndex, OutTextId)
```

<a id="sym-423786"></a>

## AJA::AJADeviceScanner::GetDeviceInfo

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 90 · function

```
bool AJA::AJADeviceScanner::GetDeviceInfo(int32_t InDeviceIndex,DeviceInfo & OutDeviceInfo) const
```

Возвращает результат Scanner->GetDeviceInfo с аргументами InDeviceIndex, OutDeviceInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Scanner->GetDeviceInfo(InDeviceIndex, OutDeviceInfo)
```

<a id="sym-423787"></a>

## AJA::AJAVideoFormats::VideoFormatDescriptor::VideoFormatDescriptor

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 97 · function

```
AJA::AJAVideoFormats::VideoFormatDescriptor::VideoFormatDescriptor()
```

Границы Ctags · строки 97–99

```
99 Пустое тело функции.
```

<a id="sym-423788"></a>

## AJA::AJAVideoFormats::AJAVideoFormats

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 101 · function

```
AJA::AJAVideoFormats::AJAVideoFormats(int32_t InDeviceId)
```

AST · строки 101–104

```
103 Записывает в Formats значение new AJA::Private::VideoFormatsScanner(InDeviceId)
```

<a id="sym-423789"></a>

## AJA::AJAVideoFormats::~AJAVideoFormats

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 106 · function

```
AJA::AJAVideoFormats::~AJAVideoFormats()
```

AST · строки 106–109

```
108 Операция — delete Formats
```

<a id="sym-423790"></a>

## AJA::AJAVideoFormats::GetNumSupportedFormat

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 111 · function

```
int32_t AJA::AJAVideoFormats::GetNumSupportedFormat() const
```

AST · строки 111–114

```
113 Возвращает (int32_t)Formats->FormatList.size()
```

<a id="sym-423791"></a>

## AJA::AJAVideoFormats::GetSupportedFormat

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 116 · function

```
AJAVideoFormats::VideoFormatDescriptor AJA::AJAVideoFormats::GetSupportedFormat(int32_t InIndex) const
```

AST · строки 116–123

```
118 Если (InIndex < Formats->FormatList.size())
120   Возвращает Formats->FormatList[InIndex]
122 Возвращает AJAVideoFormats::VideoFormatDescriptor()
```

<a id="sym-423792"></a>

## AJA::AJAVideoFormats::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 125 · function

```
AJAVideoFormats::VideoFormatDescriptor AJA::AJAVideoFormats::GetVideoFormat(FAJAVideoFormat InVideoFormatIndex)
```

Возвращает результат Private::VideoFormatsScanner::GetVideoFormat с аргументами InVideoFormatIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Private::VideoFormatsScanner::GetVideoFormat(InVideoFormatIndex)
```

<a id="sym-423793"></a>

## AJA::AJAVideoFormats::VideoFormatToString

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 130 · function

```
std::string AJA::AJAVideoFormats::VideoFormatToString(FAJAVideoFormat InVideoFormatIndex)
```

AST · строки 130–140

```
132 Объявляет — NTV2VideoFormat NativeVideoFormat;
134 Если (!AJA::Private::Helpers::TryVideoFormatIndexToNTV2VideoFormat(InVideoFormatIndex, NativeVideoFormat))
136   Возвращает ""
139 Возвращает NTV2VideoFormatToString(NativeVideoFormat)
```

<a id="sym-423794"></a>

## AJA::AJAVideoFormats::VideoFormatToString

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 142 · function

```
bool AJA::AJAVideoFormats::VideoFormatToString(FAJAVideoFormat InVideoFormatIndex,char * OutCStr,uint32_t MaxLen)
```

AST · строки 142–158

```
144 Если (!OutCStr || (MaxLen < 1))
146   Возвращает false
149 Объявляет — std::string VideoFormatStdStr = VideoFormatToString(InVideoFormatIndex);
151 Если (!VideoFormatStdStr.length() || (VideoFormatStdStr.length() >= MaxLen))
153   Записывает в OutCStr[0] значение '\0'
154   Возвращает false
157 Возвращает !strcpy_s(OutCStr, MaxLen, VideoFormatStdStr.c_str())
```

<a id="sym-423795"></a>

## AJA::IAJASyncChannelCallbackInterface::IAJASyncChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 162 · function

```
AJA::IAJASyncChannelCallbackInterface::IAJASyncChannelCallbackInterface()
```

AST · строки 162–163

```
163 Пустое тело функции.
```

<a id="sym-423796"></a>

## AJA::IAJASyncChannelCallbackInterface::~IAJASyncChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 165 · function

```
AJA::IAJASyncChannelCallbackInterface::~IAJASyncChannelCallbackInterface()
```

AST · строки 165–166

```
166 Пустое тело функции.
```

<a id="sym-423797"></a>

## AJA::AJASyncChannelOptions::AJASyncChannelOptions

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 170 · function

```
AJA::AJASyncChannelOptions::AJASyncChannelOptions(const TCHAR * DebugName)
```

AST · строки 170–179

```
171 Инициализирует — : CallbackInterface(nullptr) , TransportType(ETransportType::TT_SdiSingle) , ChannelIndex(-1) , TimecodeFormat(AJA::ETimecodeFormat::TCF_LTC) , bOutput(false) , bWaitForFrameToBeReady(false) , bAutoDetectFormat(false)
178 Пустое тело функции.
```

<a id="sym-423798"></a>

## AJA::AJASyncChannel::AJASyncChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 183 · function

```
AJA::AJASyncChannel::AJASyncChannel()
```

AST · строки 183–186

```
185 Записывает в Channel значение new Private::SyncChannel()
```

<a id="sym-423799"></a>

## AJA::AJASyncChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 188 · function

```
bool AJA::AJASyncChannel::Initialize(const AJADeviceOptions & InDevice,const AJASyncChannelOptions & InOption)
```

Возвращает результат Channel->Initialize с аргументами InDevice, InOption. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает Channel->Initialize(InDevice, InOption)
```

<a id="sym-423800"></a>

## AJA::AJASyncChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 193 · function

```
void AJA::AJASyncChannel::Uninitialize()
```

Передаёт управление Channel->Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает Channel->Uninitialize()
```

<a id="sym-423801"></a>

## AJA::AJASyncChannel::~AJASyncChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 198 · function

```
AJA::AJASyncChannel::~AJASyncChannel()
```

AST · строки 198–201

```
200 Операция — delete Channel
```

<a id="sym-423802"></a>

## AJA::AJASyncChannel::WaitForSync

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 203 · function

```
bool AJA::AJASyncChannel::WaitForSync() const
```

AST · строки 203–206

```
205 Возвращает Channel ? Channel->WaitForSync() : false
```

<a id="sym-423803"></a>

## AJA::AJASyncChannel::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 208 · function

```
bool AJA::AJASyncChannel::GetTimecode(FTimecode & OutTimecode) const
```

AST · строки 208–211

```
210 Возвращает Channel ? Channel->GetTimecode(OutTimecode) : false
```

<a id="sym-423804"></a>

## AJA::AJASyncChannel::GetSyncCount

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 213 · function

```
bool AJA::AJASyncChannel::GetSyncCount(uint32_t & OutCount) const
```

AST · строки 213–216

```
215 Возвращает Channel ? Channel->GetSyncCount(OutCount) : false
```

<a id="sym-423805"></a>

## AJA::AJASyncChannel::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 218 · function

```
bool AJA::AJASyncChannel::GetVideoFormat(FAJAVideoFormat & OutVideoFormat)
```

AST · строки 218–230

```
220 Если (!Channel)
222   Возвращает false
225 Объявляет — NTV2VideoFormat NativeVideoFormat;
226 Объявляет — const bool bValidFormat = Channel->GetVideoFormat(NativeVideoFormat);
227 Записывает в OutVideoFormat значение FAJAVideoFormat(NativeVideoFormat)
229 Возвращает bValidFormat
```

<a id="sym-423806"></a>

## AJA::IAJATimecodeChannelCallbackInterface::IAJATimecodeChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 234 · function

```
AJA::IAJATimecodeChannelCallbackInterface::IAJATimecodeChannelCallbackInterface()
```

AST · строки 234–235

```
235 Пустое тело функции.
```

<a id="sym-423807"></a>

## AJA::IAJATimecodeChannelCallbackInterface::~IAJATimecodeChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 237 · function

```
AJA::IAJATimecodeChannelCallbackInterface::~IAJATimecodeChannelCallbackInterface()
```

AST · строки 237–238

```
238 Пустое тело функции.
```

<a id="sym-423808"></a>

## AJA::AJATimecodeChannelOptions::AJATimecodeChannelOptions

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 242 · function

```
AJA::AJATimecodeChannelOptions::AJATimecodeChannelOptions(const TCHAR * DebugName)
```

AST · строки 242–254

```
243 Инициализирует — : CallbackInterface(nullptr) , bUseDedicatedPin(false) , bReadTimecodeFromReferenceIn(false) , LTCSourceIndex(1) , LTCFrameRateNumerator(0) , LTCFrameRateDenominator(1) , TransportType(ETransportType::TT_SdiSingle) , ChannelIndex(-1) , TimecodeFormat(AJA::ETimecodeFormat::TCF_LTC) , bAutoDetectFormat(false)
253 Пустое тело функции.
```

<a id="sym-423809"></a>

## AJA::AJATimecodeChannel::AJATimecodeChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 258 · function

```
AJA::AJATimecodeChannel::AJATimecodeChannel()
```

AST · строки 258–261

```
260 Записывает в Channel значение new Private::TimecodeChannel()
```

<a id="sym-423810"></a>

## AJA::AJATimecodeChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 263 · function

```
bool AJA::AJATimecodeChannel::Initialize(const AJADeviceOptions & InDevice,const AJATimecodeChannelOptions & InOption)
```

Возвращает результат Channel->Initialize с аргументами InDevice, InOption. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает Channel->Initialize(InDevice, InOption)
```

<a id="sym-423811"></a>

## AJA::AJATimecodeChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 268 · function

```
void AJA::AJATimecodeChannel::Uninitialize()
```

Передаёт управление Channel->Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Channel->Uninitialize()
```

<a id="sym-423812"></a>

## AJA::AJATimecodeChannel::~AJATimecodeChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 273 · function

```
AJA::AJATimecodeChannel::~AJATimecodeChannel()
```

AST · строки 273–276

```
275 Операция — delete Channel
```

<a id="sym-423813"></a>

## AJA::AJATimecodeChannel::GetTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 278 · function

```
bool AJA::AJATimecodeChannel::GetTimecode(FTimecode & OutTimecode) const
```

AST · строки 278–281

```
280 Возвращает Channel ? Channel->GetTimecode(OutTimecode) : false
```

<a id="sym-423814"></a>

## AJA::AJAInputFrameData::AJAInputFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 285 · function

```
AJA::AJAInputFrameData::AJAInputFrameData()
```

AST · строки 285–287

```
286 Инициализирует — :FramesDropped(0)
287 Пустое тело функции.
```

<a id="sym-423815"></a>

## AJA::AJAOutputFrameData::AJAOutputFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 291 · function

```
AJA::AJAOutputFrameData::AJAOutputFrameData()
```

AST · строки 291–293

```
292 Инициализирует — : FramesLost(0)
293 Пустое тело функции.
```

<a id="sym-423816"></a>

## AJA::AJAAncillaryFrameData::AJAAncillaryFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 297 · function

```
AJA::AJAAncillaryFrameData::AJAAncillaryFrameData()
```

AST · строки 297–300

```
299 Вызывает memset(this, 0, sizeof(AJAAncillaryFrameData))
```

<a id="sym-423817"></a>

## AJA::AJAAudioFrameData::AJAAudioFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 304 · function

```
AJA::AJAAudioFrameData::AJAAudioFrameData()
```

AST · строки 304–307

```
306 Вызывает memset(this, 0, sizeof(AJAAudioFrameData))
```

<a id="sym-423818"></a>

## AJA::AJAVideoFrameData::AJAVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 311 · function

```
AJA::AJAVideoFrameData::AJAVideoFrameData()
```

AST · строки 311–314

```
313 Вызывает memset(this, 0, sizeof(AJAVideoFrameData))
```

<a id="sym-423819"></a>

## AJA::AJARequestInputBufferData::AJARequestInputBufferData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 318 · function

```
AJA::AJARequestInputBufferData::AJARequestInputBufferData()
```

AST · строки 318–321

```
320 Вызывает memset(this, 0, sizeof(AJARequestInputBufferData))
```

<a id="sym-423820"></a>

## AJA::AJARequestedInputBufferData::AJARequestedInputBufferData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 325 · function

```
AJA::AJARequestedInputBufferData::AJARequestedInputBufferData()
```

AST · строки 325–328

```
327 Вызывает memset(this, 0, sizeof(AJARequestedInputBufferData))
```

<a id="sym-423821"></a>

## AJA::IAJAInputOutputChannelCallbackInterface::IAJAInputOutputChannelCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 332 · function

```
AJA::IAJAInputOutputChannelCallbackInterface::IAJAInputOutputChannelCallbackInterface()
```

AST · строки 332–334

```
333 Пустое тело функции.
```

<a id="sym-423822"></a>

## AJA::AJAInputOutputChannelOptions::AJAInputOutputChannelOptions

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 338 · function

```
AJA::AJAInputOutputChannelOptions::AJAInputOutputChannelOptions(const TCHAR * DebugName,uint32_t InChannelIndex)
```

AST · строки 338–354

```
339 Инициализирует — : CallbackInterface(nullptr) , NumberOfAudioChannel(8) , TransportType(ETransportType::TT_SdiSingle) , ChannelIndex(InChannelIndex) , SynchronizeChannelIndex(InChannelIndex) , KeyChannelIndex(InChannelIndex) , OutputNumberOfBuffers(2) , VideoFormatIndex(NTV2VideoFormat::NTV2_FORMAT_1080p_3000) , PixelFormat(AJA::EPixelFormat::PF_8BIT_YCBCR) , TimecodeFormat(AJA::ETimecodeFormat::TCF_LTC) , OutputReferenceType(EAJAReferenceType::EAJA_REFERENCETYPE_FREERUN) , Options(0)
352 Записывает в bUseVideo значение true
353 Записывает в bDisplayWarningIfDropFrames значение true
```

<a id="sym-423823"></a>

## AJA::AJAInputChannel::AJAInputChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 358 · function

```
AJA::AJAInputChannel::AJAInputChannel()
```

AST · строки 358–361

```
360 Записывает в Channel значение new Private::InputChannel()
```

<a id="sym-423824"></a>

## AJA::AJAInputChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 363 · function

```
bool AJA::AJAInputChannel::Initialize(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & Options)
```

Возвращает результат Channel->Initialize с аргументами InDevice, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает Channel->Initialize(InDevice, Options)
```

<a id="sym-423825"></a>

## AJA::AJAInputChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 368 · function

```
void AJA::AJAInputChannel::Uninitialize()
```

Передаёт управление Channel->Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает Channel->Uninitialize()
```

<a id="sym-423826"></a>

## AJA::AJAInputChannel::~AJAInputChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 373 · function

```
AJA::AJAInputChannel::~AJAInputChannel()
```

AST · строки 373–376

```
375 Операция — delete Channel
```

<a id="sym-423827"></a>

## AJA::AJAInputChannel::GetFrameDropCount

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 378 · function

```
uint32_t AJA::AJAInputChannel::GetFrameDropCount() const
```

AST · строки 378–381

```
380 Возвращает Channel ? Channel->GetCurrentAutoCirculateStatus().GetDroppedFrameCount() : 0
```

<a id="sym-423828"></a>

## AJA::AJAInputChannel::GetOptions

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 383 · function

```
const AJAInputOutputChannelOptions & AJA::AJAInputChannel::GetOptions() const
```

Границы Ctags · строки 383–388

```
385 Объявляет — static AJAInputOutputChannelOptions InvalidOptions(TEXT("InvalidOptions"), 0);
387 Возвращает Channel ? Channel->GetOptions() : InvalidOptions
```

<a id="sym-423829"></a>

## AJA::AJAInputChannel::GetDeviceOptions

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 390 · function

```
const AJADeviceOptions & AJA::AJAInputChannel::GetDeviceOptions() const
```

Границы Ctags · строки 390–394

```
392 Объявляет — static AJADeviceOptions InvalidOptions(0);
393 Возвращает Channel ? Channel->GetDeviceOptions() : InvalidOptions
```

<a id="sym-423830"></a>

## AJA::AJAOutputFrameBufferData::AJAOutputFrameBufferData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 400 · function

```
AJA::AJAOutputFrameBufferData::AJAOutputFrameBufferData()
```

AST · строки 400–404

```
401 Инициализирует — : FrameIdentifier(InvalidFrameIdentifier) , bEvenFrame(false)
403 Пустое тело функции.
```

<a id="sym-423831"></a>

## AJA::AJAOutputChannel::AJAOutputChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 408 · function

```
AJA::AJAOutputChannel::AJAOutputChannel()
```

AST · строки 408–411

```
410 Записывает в Channel значение new Private::OutputChannel()
```

<a id="sym-423832"></a>

## AJA::AJAOutputChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 413 · function

```
bool AJA::AJAOutputChannel::Initialize(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & Options)
```

Возвращает результат Channel->Initialize с аргументами InDevice, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает Channel->Initialize(InDevice, Options)
```

<a id="sym-423833"></a>

## AJA::AJAOutputChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 418 · function

```
void AJA::AJAOutputChannel::Uninitialize(TPromise<void> Promise)
```

AST · строки 418–421

```
420 Вызывает Channel->Uninitialize(MoveTemp(Promise))
```

<a id="sym-423834"></a>

## AJA::AJAOutputChannel::~AJAOutputChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 423 · function

```
AJA::AJAOutputChannel::~AJAOutputChannel()
```

AST · строки 423–426

```
425 Операция — delete Channel
```

<a id="sym-423835"></a>

## AJA::AJAOutputChannel::SetAncillaryFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 428 · function

```
bool AJA::AJAOutputChannel::SetAncillaryFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * AncillaryBuffer,uint32_t AncillaryBufferSize)
```

AST · строки 428–431

```
430 Возвращает Channel ? Channel->SetAncillaryFrameData(InFrameData, AncillaryBuffer, AncillaryBufferSize) : false
```

<a id="sym-423836"></a>

## AJA::AJAOutputChannel::SetAudioFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 433 · function

```
bool AJA::AJAOutputChannel::SetAudioFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * AudioBuffer,uint32_t AudioBufferSize)
```

AST · строки 433–436

```
435 Возвращает Channel ? Channel->SetAudioFrameData(InFrameData, AudioBuffer, AudioBufferSize) : false
```

<a id="sym-423837"></a>

## AJA::AJAOutputChannel::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 438 · function

```
bool AJA::AJAOutputChannel::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,uint8_t * VideoBuffer,uint32_t VideoBufferSize)
```

AST · строки 438–441

```
440 Возвращает Channel ? Channel->SetVideoFrameData(InFrameData, VideoBuffer, VideoBufferSize) : false
```

<a id="sym-423838"></a>

## AJA::AJAOutputChannel::SetVideoFrameData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 443 · function

```
bool AJA::AJAOutputChannel::SetVideoFrameData(const AJAOutputFrameBufferData & InFrameData,FRHITexture * RHITexture)
```

AST · строки 443–446

```
445 Возвращает Channel ? Channel->SetVideoFrameData(InFrameData, RHITexture) : false
```

<a id="sym-423839"></a>

## AJA::AJAOutputChannel::DMAWriteAudio

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 448 · function

```
bool AJA::AJAOutputChannel::DMAWriteAudio(const uint8 * Buffer,int32 BufferSize)
```

AST · строки 448–451

```
450 Возвращает Channel ? Channel->DMAWriteAudio(Buffer, BufferSize) : false
```

<a id="sym-423840"></a>

## AJA::AJAOutputChannel::ShouldCaptureThisFrame

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 453 · function

```
bool AJA::AJAOutputChannel::ShouldCaptureThisFrame(::FTimecode Timecode,uint32 SourceFrameNumber)
```

AST · строки 453–456

```
455 Возвращает Channel ? Channel->ShouldCaptureThisFrame(Timecode, SourceFrameNumber) : false
```

<a id="sym-423841"></a>

## AJA::AJAOutputChannel::GetOutputDimension

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 458 · function

```
bool AJA::AJAOutputChannel::GetOutputDimension(uint32_t & OutWidth,uint32_t & OutHeight) const
```

AST · строки 458–461

```
460 Возвращает Channel ? Channel->GetOutputDimension(OutWidth, OutHeight) : false
```

<a id="sym-423842"></a>

## AJA::AJAOutputChannel::GetNumAudioSamplesPerFrame

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 463 · function

```
int32_t AJA::AJAOutputChannel::GetNumAudioSamplesPerFrame(const AJAOutputFrameBufferData & InFrameData) const
```

AST · строки 463–466

```
465 Возвращает Channel ? Channel->GetNumAudioSamplesPerFrame(InFrameData) : 0
```

<a id="sym-423843"></a>

## AJA::IAJAAutoDetectCallbackInterface::IAJAAutoDetectCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 470 · function

```
AJA::IAJAAutoDetectCallbackInterface::IAJAAutoDetectCallbackInterface()
```

AST · строки 470–472

```
471 Пустое тело функции.
```

<a id="sym-423844"></a>

## AJA::IAJAAutoDetectCallbackInterface::~IAJAAutoDetectCallbackInterface

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 474 · function

```
AJA::IAJAAutoDetectCallbackInterface::~IAJAAutoDetectCallbackInterface()
```

AST · строки 474–476

```
475 Пустое тело функции.
```

<a id="sym-423845"></a>

## AJA::AJAAutoDetectChannel::AutoDetectChannelData::AutoDetectChannelData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 478 · function

```
AJA::AJAAutoDetectChannel::AutoDetectChannelData::AutoDetectChannelData()
```

Границы Ctags · строки 478–481

```
481 Пустое тело функции.
```

<a id="sym-423846"></a>

## AJA::AJAAutoDetectChannel::AJAAutoDetectChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 483 · function

```
AJA::AJAAutoDetectChannel::AJAAutoDetectChannel()
```

AST · строки 483–486

```
485 Записывает в AutoChannel значение new AJA::Private::AutoDetectChannel()
```

<a id="sym-423847"></a>

## AJA::AJAAutoDetectChannel::~AJAAutoDetectChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 488 · function

```
AJA::AJAAutoDetectChannel::~AJAAutoDetectChannel()
```

AST · строки 488–491

```
490 Операция — delete AutoChannel
```

<a id="sym-423848"></a>

## AJA::AJAAutoDetectChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 493 · function

```
bool AJA::AJAAutoDetectChannel::Initialize(IAJAAutoDetectCallbackInterface * InCallbackInterface)
```

Возвращает результат AutoChannel->Initialize с аргументами InCallbackInterface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает AutoChannel->Initialize(InCallbackInterface)
```

<a id="sym-423849"></a>

## AJA::AJAAutoDetectChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 498 · function

```
void AJA::AJAAutoDetectChannel::Uninitialize()
```

Передаёт управление AutoChannel->Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает AutoChannel->Uninitialize()
```

<a id="sym-423850"></a>

## AJA::AJAAutoDetectChannel::GetNumOfChannelData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 503 · function

```
int32_t AJA::AJAAutoDetectChannel::GetNumOfChannelData() const
```

AST · строки 503–506

```
505 Возвращает (int32_t)AutoChannel->GetFoundChannels().size()
```

<a id="sym-423851"></a>

## AJA::AJAAutoDetectChannel::GetChannelData

Plugins/Media/AjaMedia/Source/Aja/Private/AJA.cpp, строка 508 · function

```
AJAAutoDetectChannel::AutoDetectChannelData AJA::AJAAutoDetectChannel::GetChannelData(int32_t InIndex) const
```

AST · строки 508–516

```
510 Объявляет — std::vector<AJAAutoDetectChannel::AutoDetectChannelData> FoundChannel = AutoChannel->GetFoundChannels();
511 Если (InIndex < FoundChannel.size() && InIndex >= 0)
513   Возвращает FoundChannel[InIndex]
515 Возвращает AJAAutoDetectChannel::AutoDetectChannelData()
```

<a id="sym-423852"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AjaMedia/Source/Aja/Private/AjaCoreModule.cpp, строка 4 · prototype

```
DEFINE_LOG_CATEGORY(LogAjaCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-423853"></a>

## IMPLEMENT_MODULE

Plugins/Media/AjaMedia/Source/Aja/Private/AjaCoreModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FAjaCoreModule,AjaCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-423854"></a>

## AJA::Private::AutoDetectChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 13 · function

```
bool AJA::Private::AutoDetectChannel::Initialize(IAJAAutoDetectCallbackInterface * InCallbackInterface)
```

AST · строки 13–31

```
15 Вызывает Uninitialize()
16 Вызывает AutoDetectImplementation.reset(new AutoDetectChannelImpl(InCallbackInterface))
18 Объявляет — bool bResult = AutoDetectImplementation->CanInitialize();
19 Если (bResult)
22   Объявляет — AJADeviceOptions DeviceOption = AJADeviceOptions(0);
24   Записывает в Device значение DeviceCache::GetDevice(DeviceOption)
25   Объявляет — std::shared_ptr<AutoDetectChannelInitialize_DeviceCommand> SharedCommand(new AutoDetectChannelInitialize_DeviceCommand(Device, AutoDetectImplementation));
26   Записывает в InitializeCommand значение SharedCommand
27   Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
30 Возвращает bResult
```

<a id="sym-423855"></a>

## AJA::Private::AutoDetectChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 33 · function

```
void AJA::Private::AutoDetectChannel::Uninitialize()
```

AST · строки 33–56

```
35 Если (AutoDetectImplementation)
37   Объявляет — std::shared_ptr<AutoDetectChannelInitialize_DeviceCommand> SharedCommand = InitializeCommand.lock();
38   Если (SharedCommand && Device)
40     Вызывает Device->RemoveCommand(std::static_pointer_cast<DeviceCommand>(SharedCommand))
43   Вызывает AutoDetectImplementation->Uninitialize()
45   Если (Device)
47     Объявляет — std::shared_ptr<AutoDetectChannelUninitialize_DeviceCommand> UninitializeCommand;
48     Вызывает UninitializeCommand.reset(new AutoDetectChannelUninitialize_DeviceCommand(Device, AutoDetectImplementation))
49     Вызывает Device->AddCommand(std::static_pointer_cast<DeviceCommand>(UninitializeCommand))
53 Вызывает InitializeCommand.reset()
54 Вызывает AutoDetectImplementation.reset()
55 Вызывает Device.reset()
```

<a id="sym-423856"></a>

## AJA::Private::AutoDetectChannel::GetFoundChannels

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 58 · function

```
std::vector<AJAAutoDetectChannel::AutoDetectChannelData> AJA::Private::AutoDetectChannel::GetFoundChannels() const
```

AST · строки 58–65

```
60 Если (AutoDetectImplementation)
62   Возвращает AutoDetectImplementation->GetFoundChannels()
64 Возвращает std::vector<AJAAutoDetectChannel::AutoDetectChannelData>()
```

<a id="sym-423857"></a>

## AJA::Private::AutoDetectChannelInitialize_DeviceCommand::AutoDetectChannelInitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 69 · function

```
AJA::Private::AutoDetectChannelInitialize_DeviceCommand::AutoDetectChannelInitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<AutoDetectChannelImpl> & InChannel)
```

AST · строки 69–72

```
70 Инициализирует — : DeviceCommand(InConnection) , AutoDetectImplementation(InChannel)
72 Пустое тело функции.
```

<a id="sym-423858"></a>

## AJA::Private::AutoDetectChannelInitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 74 · function

```
void AJA::Private::AutoDetectChannelInitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

AST · строки 74–85

```
76 Объявляет — std::shared_ptr<AutoDetectChannelImpl> Shared = AutoDetectImplementation.lock();
77 Если (Shared)
79   Если (!Shared->Thread_Initialize(InCommandList))
81     Вызывает Shared->Thread_Destroy(InCommandList)
84 Вызывает AutoDetectImplementation.reset()
```

<a id="sym-423859"></a>

## AJA::Private::AutoDetectChannelUninitialize_DeviceCommand::AutoDetectChannelUninitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 89 · function

```
AJA::Private::AutoDetectChannelUninitialize_DeviceCommand::AutoDetectChannelUninitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<AutoDetectChannelImpl> & InChannel)
```

AST · строки 89–92

```
90 Инициализирует — : DeviceCommand(InConnection) , AutoDetectImplementation(InChannel)
92 Пустое тело функции.
```

<a id="sym-423860"></a>

## AJA::Private::AutoDetectChannelUninitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 94 · function

```
void AJA::Private::AutoDetectChannelUninitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

AST · строки 94–99

```
97 Вызывает AutoDetectImplementation->Thread_Destroy(InCommandList)
98 Вызывает AutoDetectImplementation.reset()
```

<a id="sym-423861"></a>

## AJA::Private::AutoDetectChannelImpl::AutoDetectChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 103 · function

```
AJA::Private::AutoDetectChannelImpl::AutoDetectChannelImpl(IAJAAutoDetectCallbackInterface * InCallbackInterface)
```

AST · строки 103–109

```
104 Инициализирует — : CallbackInterface(InCallbackInterface) //, Card(nullptr) , bStopRequested(false) , bProcessCompleted(false)
108 Пустое тело функции.
```

<a id="sym-423862"></a>

## AJA::Private::AutoDetectChannelImpl::~AutoDetectChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 111 · function

```
AJA::Private::AutoDetectChannelImpl::~AutoDetectChannelImpl()
```

AST · строки 111–114

```
112 Пустое тело функции.
```

<a id="sym-423863"></a>

## AJA::Private::AutoDetectChannelImpl::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 116 · function

```
bool AJA::Private::AutoDetectChannelImpl::CanInitialize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-423864"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 121 · function

```
bool AJA::Private::AutoDetectChannelImpl::Thread_Initialize(DeviceConnection::CommandList & InCommandList)
```

AST · строки 121–127

```
123 Объявляет — bool bResult = Thread_Configure(InCommandList);
124 Записывает в bProcessCompleted значение true
125 Вызывает Thread_OnInitializationCompleted(bResult)
126 Возвращает bResult
```

<a id="sym-423865"></a>

## AJA::Private::AutoDetectChannelImpl::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 129 · function

```
void AJA::Private::AutoDetectChannelImpl::Uninitialize()
```

AST · строки 129–134

```
131 Объявляет — AJAAutoLock AutoLock(&Lock);
132 Записывает в CallbackInterface значение nullptr
133 Записывает в bStopRequested значение true
```

<a id="sym-423866"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 136 · function

```
void AJA::Private::AutoDetectChannelImpl::Thread_Destroy(DeviceConnection::CommandList & InCommandList)
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-423867"></a>

## AJA::Private::AutoDetectChannelImpl::GetFoundChannels

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 140 · function

```
std::vector<AJAAutoDetectChannel::AutoDetectChannelData> AJA::Private::AutoDetectChannelImpl::GetFoundChannels() const
```

AST · строки 140–147

```
142 Если (bProcessCompleted)
144   Возвращает FoundChannels
146 Возвращает std::vector<AJAAutoDetectChannel::AutoDetectChannelData>()
```

<a id="sym-423868"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 149 · function

```
void AJA::Private::AutoDetectChannelImpl::Thread_OnInitializationCompleted(bool bSucceed)
```

AST · строки 149–156

```
151 Объявляет — AJAAutoLock AutoLock(&Lock);
152 Если (CallbackInterface && !bStopRequested)
154   Вызывает CallbackInterface->OnCompletion(bSucceed)
```

<a id="sym-423869"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_Configure

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 158 · function

```
bool AJA::Private::AutoDetectChannelImpl::Thread_Configure(DeviceConnection::CommandList & InCommandList)
```

AST · строки 158–202

```
160 Если (bStopRequested)
162   Возвращает false
165 Если (!CanInitialize())
167   Возвращает false
170 Если (bStopRequested)
172   Возвращает false
175 Объявляет — std::unique_ptr<DeviceScanner> Scanner = std::make_unique<DeviceScanner>();
177 Объявляет — const int32_t NumberOfDevices = Scanner->GetNumDevices();
178 Цикл — for (int32_t DeviceIndex = 0; DeviceIndex < NumberOfDevices; ++DeviceIndex)
180   Если (bStopRequested)
182     Возвращает false
185   Объявляет — AJADeviceScanner::DeviceInfo DeviceInfo;
186   Объявляет — bool bValidDeviceInfo = Scanner->GetDeviceInfo(DeviceIndex, DeviceInfo);
187   Записывает в bValidDeviceInfo значение bValidDeviceInfo && DeviceInfo.bIsSupported
189   Если (!bValidDeviceInfo)
191     Вызывает UE_LOGF(LogTemp, Display, "AutoDetectChannel: Device %d is not valid.\n", DeviceIndex)
192     Выходит из ближайшего цикла или switch — break;
195   Если (!Thread_Detect(DeviceIndex, DeviceInfo))
197     Выходит из ближайшего цикла или switch — break;
201 Возвращает !bStopRequested
```

<a id="sym-423870"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_Detect

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.cpp, строка 204 · function

```
bool AJA::Private::AutoDetectChannelImpl::Thread_Detect(int32_t InDeviceIndex,const AJADeviceScanner::DeviceInfo & InDeviceInfo)
```

AST · строки 204–283

```
206 Объявляет — std::unique_ptr<CNTV2Card> NewCard = std::make_unique<CNTV2Card>(InDeviceIndex);
208 Объявляет — uint32_t Counter = 0;
209 Цикл с условием — while (!NewCard->IsDeviceReady())
211   Объявляет — const DWORD SleepMilli = 10;
212   Объявляет — const DWORD TimeoutMilli = 2000;
213   Если (Counter * SleepMilli > TimeoutMilli)
215     Вызывает UE_LOGF(LogTemp, Display, "AutoDetectChannel: Can't get the %d device initialized.\n", InDeviceIndex)
216     Возвращает false
218   Операция — ++Counter
219   Вызывает ::Sleep(SleepMilli)
223 Объявляет — NTV2EveryFrameTaskMode TaskMode;
224 Вызывает NewCard->GetEveryFrameServices(TaskMode)
226 Вызывает NewCard->SetEveryFrameServices(NTV2_OEM_TASKS)
228 Вызывает ::Sleep(50 * 1)
230 Объявляет — const bool bIsSDI = true;
231 Объявляет — const bool bHasBiDirectionalSDI = ::NTV2DeviceHasBiDirectionalSDI(NewCard->GetDeviceID());
233 Объявляет — std::vector<NTV2Channel> ChannelsToEnable;
235 Цикл — for (int32_t InputSourceIndex = 0; InputSourceIndex < InDeviceInfo.NumSdiInput; ++InputSourceIndex)
237   Объявляет — const NTV2Channel Channel = NTV2Channel(InputSourceIndex);
239   Объявляет — bool bChannelEnabled = false;
240   Вызывает AJA_CHECK(NewCard->IsChannelEnabled(Channel, bChannelEnabled))
241   Если (!bChannelEnabled)
243     Вызывает ChannelsToEnable.push_back(Channel)
244     Вызывает AJA_CHECK(NewCard->EnableChannel(Channel))
247   Если (bHasBiDirectionalSDI)
249     Вызывает AJA_CHECK(NewCard->SetSDITransmitEnable(Channel, false))
253 Вызывает ::Sleep(50 * 12)
255 Цикл — for (int32_t InputSourceIndex = 0; InputSourceIndex < InDeviceInfo.NumSdiInput; ++InputSourceIndex)
257   Объявляет — const NTV2Channel Channel = NTV2Channel(InputSourceIndex);
258   Объявляет — const NTV2InputSource InputSource = bIsSDI ? GetNTV2InputSourceForIndex(InputSourceIndex) : GetNTV2HDMIInputSourceForIndex(InputSourceIndex);
260   Объявляет — bool bIsProgressive = true;
261   Объявляет — NTV2VideoFormat FoundVideoFormat = NewCard->GetInputVideoFormat(InputSource, bIsProgressive);
263   Если (FoundVideoFormat != NTV2_FORMAT_UNKNOWN)
265     Объявляет — AJAAutoDetectChannel::AutoDetectChannelData AutoData;
266     Записывает в AutoData.DeviceIndex значение InDeviceIndex
267     Записывает в AutoData.ChannelIndex значение InputSourceIndex
268     Записывает в AutoData.DetectedVideoFormat значение FoundVideoFormat
269     Записывает в AutoData.TimecodeFormat значение Helpers::GetTimecodeFormat(NewCard.get(), Channel)
271     Вызывает FoundChannels.push_back(AutoData)
275 Перебор — for (NTV2Channel Channel : ChannelsToEnable)
277   Вызывает AJA_CHECK(NewCard->DisableChannel(Channel))
280 Вызывает NewCard->SetEveryFrameServices(TaskMode)
282 Возвращает true
```

<a id="sym-423871"></a>

## AJA::Private::AutoDetectChannel::AutoDetectChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 25 · prototype

```
AJA::Private::AutoDetectChannel::AutoDetectChannel()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-423872"></a>

## AJA::Private::AutoDetectChannel::AutoDetectChannel

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 26 · prototype

```
AJA::Private::AutoDetectChannel::AutoDetectChannel(const AutoDetectChannel &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-423873"></a>

## AJA::Private::AutoDetectChannel::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 27 · prototype

```
AutoDetectChannel & AJA::Private::AutoDetectChannel::operator =(const AutoDetectChannel &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-423874"></a>

## AJA::Private::AutoDetectChannel::Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 29 · prototype

```
bool AJA::Private::AutoDetectChannel::Initialize(IAJAAutoDetectCallbackInterface * InCallbackInterface)
```

[Разбор связанной реализации](symbols-0424.md#sym-423854)

<a id="sym-423875"></a>

## AJA::Private::AutoDetectChannel::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 30 · prototype

```
void AJA::Private::AutoDetectChannel::Uninitialize()
```

[Разбор связанной реализации](symbols-0424.md#sym-423855)

<a id="sym-423876"></a>

## AJA::Private::AutoDetectChannel::GetFoundChannels

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 32 · prototype

```
std::vector<AJAAutoDetectChannel::AutoDetectChannelData> AJA::Private::AutoDetectChannel::GetFoundChannels() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423856)

<a id="sym-423877"></a>

## AJA::Private::AutoDetectChannelInitialize_DeviceCommand::AutoDetectChannelInitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 45 · prototype

```
AJA::Private::AutoDetectChannelInitialize_DeviceCommand::AutoDetectChannelInitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<AutoDetectChannelImpl> & InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423857)

<a id="sym-423878"></a>

## AJA::Private::AutoDetectChannelInitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 47 · prototype

```
void AJA::Private::AutoDetectChannelInitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423858)

<a id="sym-423879"></a>

## AJA::Private::AutoDetectChannelUninitialize_DeviceCommand::AutoDetectChannelUninitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 57 · prototype

```
AJA::Private::AutoDetectChannelUninitialize_DeviceCommand::AutoDetectChannelUninitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<AutoDetectChannelImpl> & InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423859)

<a id="sym-423880"></a>

## AJA::Private::AutoDetectChannelUninitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 59 · prototype

```
void AJA::Private::AutoDetectChannelUninitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423860)

<a id="sym-423881"></a>

## AJA::Private::AutoDetectChannelImpl::AutoDetectChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 70 · prototype

```
AJA::Private::AutoDetectChannelImpl::AutoDetectChannelImpl()
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-423882"></a>

## AJA::Private::AutoDetectChannelImpl::AutoDetectChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 71 · prototype

```
AJA::Private::AutoDetectChannelImpl::AutoDetectChannelImpl(IAJAAutoDetectCallbackInterface * InCallbackInterface)
```

[Разбор связанной реализации](symbols-0424.md#sym-423861)

<a id="sym-423883"></a>

## AJA::Private::AutoDetectChannelImpl::AutoDetectChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 72 · prototype

```
AJA::Private::AutoDetectChannelImpl::AutoDetectChannelImpl(const AutoDetectChannelImpl &)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-423884"></a>

## AJA::Private::AutoDetectChannelImpl::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 73 · prototype

```
AutoDetectChannelImpl & AJA::Private::AutoDetectChannelImpl::operator =(const AutoDetectChannelImpl &)
```

Явное объявление · строки 73–73

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-423885"></a>

## AJA::Private::AutoDetectChannelImpl::~AutoDetectChannelImpl

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 74 · prototype

```
AJA::Private::AutoDetectChannelImpl::~AutoDetectChannelImpl()
```

[Разбор связанной реализации](symbols-0424.md#sym-423862)

<a id="sym-423886"></a>

## AJA::Private::AutoDetectChannelImpl::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 76 · prototype

```
bool AJA::Private::AutoDetectChannelImpl::CanInitialize() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423863)

<a id="sym-423887"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 77 · prototype

```
bool AJA::Private::AutoDetectChannelImpl::Thread_Initialize(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423864)

<a id="sym-423888"></a>

## AJA::Private::AutoDetectChannelImpl::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 78 · prototype

```
void AJA::Private::AutoDetectChannelImpl::Uninitialize()
```

[Разбор связанной реализации](symbols-0424.md#sym-423865)

<a id="sym-423889"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 79 · prototype

```
void AJA::Private::AutoDetectChannelImpl::Thread_Destroy(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423866)

<a id="sym-423890"></a>

## AJA::Private::AutoDetectChannelImpl::GetFoundChannels

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 81 · prototype

```
std::vector<AJAAutoDetectChannel::AutoDetectChannelData> AJA::Private::AutoDetectChannelImpl::GetFoundChannels() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423867)

<a id="sym-423891"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_Configure

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 93 · prototype

```
bool AJA::Private::AutoDetectChannelImpl::Thread_Configure(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423869)

<a id="sym-423892"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 94 · prototype

```
void AJA::Private::AutoDetectChannelImpl::Thread_OnInitializationCompleted(bool bSucceed)
```

[Разбор связанной реализации](symbols-0424.md#sym-423868)

<a id="sym-423893"></a>

## AJA::Private::AutoDetectChannelImpl::Thread_Detect

Plugins/Media/AjaMedia/Source/Aja/Private/AutoDetectChannel.h, строка 95 · prototype

```
bool AJA::Private::AutoDetectChannelImpl::Thread_Detect(int32_t InDeviceIndex,const AJADeviceScanner::DeviceInfo & InDeviceInfo)
```

[Разбор связанной реализации](symbols-0424.md#sym-423870)

<a id="sym-423894"></a>

## AJA::Private::IOChannelInitialize_DeviceCommand::IOChannelInitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 11 · function

```
AJA::Private::IOChannelInitialize_DeviceCommand::IOChannelInitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<ChannelThreadBase> & InChannel)
```

AST · строки 11–14

```
12 Инициализирует — : DeviceCommand(InConnection) , ChannelThread(InChannel)
14 Пустое тело функции.
```

<a id="sym-423895"></a>

## AJA::Private::IOChannelInitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 16 · function

```
void AJA::Private::IOChannelInitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

AST · строки 16–27

```
18 Объявляет — std::shared_ptr<ChannelThreadBase> Shared = ChannelThread.lock();
19 Если (Shared)
21   Если (!Shared->DeviceThread_Initialize(InCommandList))
23     Вызывает Shared->DeviceThread_Destroy(InCommandList)
26 Вызывает ChannelThread.reset()
```

<a id="sym-423896"></a>

## AJA::Private::IOChannelUninitialize_DeviceCommand::IOChannelUninitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 31 · function

```
AJA::Private::IOChannelUninitialize_DeviceCommand::IOChannelUninitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<ChannelThreadBase> & InChannel,TPromise<void> InCompletionPromise)
```

AST · строки 31–35

```
32 Инициализирует — : DeviceCommand(InConnection) , ChannelThread(InChannel) , CompletionPromise(MoveTemp(InCompletionPromise))
35 Пустое тело функции.
```

<a id="sym-423897"></a>

## AJA::Private::IOChannelUninitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 37 · function

```
void AJA::Private::IOChannelUninitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

AST · строки 37–46

```
42 Вызывает ChannelThread->FrameThread.Stop()
43 Вызывает ChannelThread->DeviceThread_Destroy(InCommandList)
44 Вызывает ChannelThread.reset()
45 Вызывает CompletionPromise.SetValue()
```

<a id="sym-423898"></a>

## AJA::Private::ChannelThreadBase::ChannelThreadBase

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 51 · function

```
AJA::Private::ChannelThreadBase::ChannelThreadBase(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & InOptions)
```

AST · строки 51–102

```
52 Инициализирует — : DeviceOption(InDevice) //, Card(nullptr) , Channel(NTV2_CHANNEL_INVALID) , KeyChannel(NTV2_CHANNEL_INVALID) , InputSource(NTV2_INPUTSOURCE_INVALID) , KeySource(NTV2_INPUTSOURCE_INVALID) , AudioSystem(NTV2_AUDIOSYSTEM_INVALID) , FormatDescriptor(NTV2_STANDARD_1080p, NTV2_FBF_8BIT_YCBCR) , TimecodeBurner(nullptr) , BaseFrameIndex(0) , AncBufferSize(0) , AncF2BufferSize(0) , AudioBufferSize(0) , VideoBufferSize(0) , bRegisteredChannel(false) , bRegisteredKeyChannel(false) , bRegisteredReference(false) , bConnectedChannel(false) , bConnectedKeyChannel(false) , bStopRequested(false) , Options(InOptions)
74 Если (Options.ChannelIndex > NTV2_MAX_NUM_CHANNELS || Options.ChannelIndex < 1)
76   Вызывает UE_LOGF(LogAjaCore, Error, "AJAChannel: The port index '%d' is invalid.\n", Options.ChannelIndex)
78 Иначе
80   Записывает в Channel значение (NTV2Channel)(Options.ChannelIndex - 1)
81   Записывает в InputSource значение GetNTV2InputSourceForIndex(Channel, Helpers::IsHdmiTransport(Options.TransportType) ? NTV2_INPUTSOURCES_HDMI : NTV2_INPUTSOURCES_SDI)
84 Если (UseKey())
86   Если (Options.KeyChannelIndex > NTV2_MAX_NUM_CHANNELS || Options.KeyChannelIndex < 1)
88     Вызывает UE_LOGF(LogAjaCore, Error, "AJAChannel: The key port index '%d' is invalid.\n", Options.KeyChannelIndex)
89     Записывает в Options.bUseKey значение false
91   Иначе
91     Если (Options.KeyChannelIndex == Options.ChannelIndex)
93       Вызывает UE_LOGF(LogAjaCore, Error, "AJAChannel: The key port index '%d' is the same as the port index '%d'.\n", Options.KeyChannelIndex, Options.ChannelIndex)
94       Записывает в Options.bUseKey значение false
96     Иначе
98       Записывает в KeyChannel значение (NTV2Channel)(Options.KeyChannelIndex - 1)
99       Записывает в KeySource значение GetNTV2InputSourceForIndex(KeyChannel, Helpers::IsHdmiTransport(Options.TransportType) ? NTV2_INPUTSOURCES_HDMI : NTV2_INPUTSOURCES_SDI)
```

<a id="sym-423899"></a>

## AJA::Private::ChannelThreadBase::~ChannelThreadBase

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 104 · function

```
AJA::Private::ChannelThreadBase::~ChannelThreadBase()
```

Передаёт управление assert с аргументами Device == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 104–108

```
107 Вызывает assert(Device == nullptr)
```

<a id="sym-423900"></a>

## AJA::Private::ChannelThreadBase::GetCurrentAutoCirculateStatus

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 110 · function

```
AUTOCIRCULATE_STATUS AJA::Private::ChannelThreadBase::GetCurrentAutoCirculateStatus() const
```

AST · строки 110–115

```
112 Объявляет — AUTOCIRCULATE_STATUS ChannelStatus;
113 Вызывает GetDevice().AutoCirculateGetStatus(Channel, ChannelStatus)
114 Возвращает ChannelStatus
```

<a id="sym-423901"></a>

## AJA::Private::ChannelThreadBase::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 117 · function

```
bool AJA::Private::ChannelThreadBase::CanInitialize() const
```

AST · строки 117–160

```
119 Если (Channel == NTV2_CHANNEL_INVALID)
121   Возвращает false
124 Если (Helpers::GetNumberOfLinkChannel(GetOptions().TransportType) != 1)
126   Если (Channel != Helpers::GetTransportTypeChannel(GetOptions().TransportType, Channel))
128     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Can't do a %s on channel '%d'. Did you mean channel '%d'?" , Helpers::TransportTypeToString(GetOptions().TransportType) , uint32_t(Channel) + 1 , uint32_t(Helpers::GetTransportTypeChannel(GetOptions().TransportType, Channel)) + 1)
132     Возвращает false
134   Если (UseKey())
136     Если (KeyChannel != Helpers::GetTransportTypeChannel(GetOptions().TransportType, KeyChannel))
138       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Can't do a %s on channel '%d'. Did you mean channel '%d'?" , Helpers::TransportTypeToString(GetOptions().TransportType) , uint32_t(KeyChannel) + 1 , uint32_t(Helpers::GetTransportTypeChannel(GetOptions().TransportType, KeyChannel)) + 1)
142       Возвращает false
145   Если (GetOptions().OutputReferenceType == AJA::EAJAReferenceType::EAJA_REFERENCETYPE_INPUT)
147     Объявляет — NTV2Channel SyncChannel = (NTV2Channel)(Options.SynchronizeChannelIndex - 1);
148     Если (SyncChannel != Helpers::GetTransportTypeChannel(GetOptions().TransportType, SyncChannel))
150       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Can't do a %s on channel '%d'. Did you mean channel '%d'?" , Helpers::TransportTypeToString(GetOptions().TransportType) , uint32_t(SyncChannel) + 1 , uint32_t(Helpers::GetTransportTypeChannel(GetOptions().TransportType, SyncChannel)) + 1)
154       Возвращает false
159 Возвращает true
```

<a id="sym-423902"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 162 · function

```
bool AJA::Private::ChannelThreadBase::DeviceThread_Initialize(DeviceConnection::CommandList & InCommandList)
```

AST · строки 162–173

```
164 Объявляет — bool bResult = ChannelThread_Initialization(InCommandList);
165 Вызывает Thread_OnInitializationCompleted(bResult)
166 Если (bResult)
168   Вызывает FrameThread.Attach(&ChannelThreadBase::StaticThread, this)
169   Вызывает FrameThread.SetPriority(AJA_ThreadPriority_High)
170   Вызывает FrameThread.Start()
172 Возвращает bResult
```

<a id="sym-423903"></a>

## AJA::Private::ChannelThreadBase::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 175 · function

```
void AJA::Private::ChannelThreadBase::Uninitialize()
```

AST · строки 175–180

```
177 Объявляет — AJAAutoLock AutoLock(&Lock);
178 Записывает в Options.CallbackInterface значение nullptr
179 Записывает в bStopRequested значение true
```

<a id="sym-423904"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 182 · function

```
void AJA::Private::ChannelThreadBase::DeviceThread_Destroy(DeviceConnection::CommandList & InCommandList)
```

AST · строки 182–238

```
184 Операция — delete TimecodeBurner
186 Если (Device)
188   Если (bConnectedKeyChannel)
190     Вызывает InCommandList.SetChannelConnected(KeyChannel, false)
193   Если (bRegisteredKeyChannel)
195     Объявляет — bool bAsOwner = true;
196     Вызывает InCommandList.UnregisterChannel(KeyChannel, bAsOwner)
199   Если (bConnectedChannel)
201     Вызывает InCommandList.SetChannelConnected(Channel, false)
205   Если (NTV2_IS_VALID_AUDIO_SYSTEM(AudioSystem))
207     Если (IsInput())
209       Вызывает GetDevice().StopAudioInput(AudioSystem)
211     Иначе
213       Вызывает GetDevice().StopAudioOutput(AudioSystem)
217   Если (bRegisteredReference)
219     Вызывает InCommandList.UnregisterReference(Channel)
222   Если (bRegisteredChannel)
224     Объявляет — bool bAsOwner = true;
225     Вызывает InCommandList.UnregisterChannel(Channel, bAsOwner)
231 Вызывает Device.reset()
233 Записывает в bRegisteredKeyChannel значение false
234 Записывает в bRegisteredReference значение false
235 Записывает в bRegisteredChannel значение false
236 Записывает в bConnectedChannel значение false
237 Записывает в bConnectedKeyChannel значение false
```

<a id="sym-423905"></a>

## AJA::Private::ChannelThreadBase::Thread_OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 240 · function

```
void AJA::Private::ChannelThreadBase::Thread_OnInitializationCompleted(bool bSucceed)
```

AST · строки 240–247

```
242 Объявляет — AJAAutoLock AutoLock(&Lock);
243 Если (GetOptions().CallbackInterface)
245   Вызывает GetOptions().CallbackInterface->OnInitializationCompleted(bSucceed)
```

<a id="sym-423906"></a>

## AJA::Private::ChannelThreadBase::ChannelThread_Initialization

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 249 · function

```
bool AJA::Private::ChannelThreadBase::ChannelThread_Initialization(DeviceConnection::CommandList & InCommandList)
```

AST · строки 249–366

```
251 Если (bStopRequested)
253   Возвращает false
255 Если (!CanInitialize())
257   Возвращает false
260 Вызывает assert(Device == nullptr)
261 Записывает в Device значение DeviceCache::GetDevice(DeviceOption)
262 Если (Device == nullptr)
264   Возвращает false
274 Если (bStopRequested)
276   Возвращает false
279 Если (!Helpers::TryVideoFormatIndexToNTV2VideoFormat(GetOptions().VideoFormatIndex, DesiredVideoFormat))
281   Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: The expected video format is invalid for %d.\n", uint32_t(Channel) + 1)
282   Возвращает false
285 Если (!Helpers::ConvertTransportForDevice(Device->GetCard(), DeviceOption.DeviceIndex, Options.TransportType, DesiredVideoFormat))
287   Возвращает false
290 Если (Options.TransportType == ETransportType::TT_SdiSingle4kTSI && GetOptions().bUseKey)
292   Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: 4k Key and Fill output is not supported for this card.\n")
293   Возвращает false
296 Если (Options.bDirectlyWriteAudio && Options.bUseAutoCirculating)
298   Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: Direct audio write is only available outside of auto-circulate mode..\n")
299   Возвращает false
302 Объявляет — const bool bConnectChannel = true;
303 Объявляет — const bool bAsOwner = true;
304 Объявляет — const bool bAsGenlock = false;
308 Записывает в Channel значение Helpers::GetOverrideChannel(InputSource, Channel, Options.TransportType)
309 Записывает в Options.ChannelIndex значение Channel + 1
311 Если (IsInput() && Options.bAutoDetectFormat)
314   Записывает в DesiredVideoFormat значение Helpers::GetLevelA(DesiredVideoFormat)
317 Если (!InCommandList.RegisterChannel(GetOptions().TransportType, InputSource, Channel, IsInput(), bAsGenlock, bConnectChannel, GetOptions().TimecodeFormat, GetOptions().PixelFormat, DesiredVideoFormat, Options.HDROptions, bAsOwner, Options.bAutoDetectFormat))
319   Возвращает false
322 Записывает в bRegisteredChannel значение true
324 Записывает в BaseFrameIndex значение Device->GetBaseFrameBufferIndex(Channel)
326 Если (bStopRequested)
328   Возвращает false
331 Если (!DeviceThread_Configure(InCommandList))
333   Возвращает false
335 Если (bStopRequested)
337   Возвращает false
340 Если (GetOptions().bBurnTimecode && UseTimecode())
342   Записывает в TimecodeBurner значение new AJATimeCodeBurn()
343   Вызывает TimecodeBurner->RenderTimeCodeFont(Helpers::ConvertToPixelFormat(GetOptions().PixelFormat), FormatDescriptor.numPixels, FormatDescriptor.numLines - FormatDescriptor.firstActiveLine)
346 Если (GetOptions().bUseAutoCirculating)
348   Если (!DeviceThread_ConfigureAutoCirculate(InCommandList))
350     Возвращает false
353 Иначе
355   Если (!DeviceThread_ConfigurePingPong(InCommandList))
357     Возвращает false
360 Если (bStopRequested)
362   Возвращает false
365 Возвращает !bStopRequested
```

<a id="sym-423907"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_Configure

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 368 · function

```
bool AJA::Private::ChannelThreadBase::DeviceThread_Configure(DeviceConnection::CommandList & InCommandList)
```

AST · строки 368–395

```
370 Если (!DeviceThread_ConfigureVideo(InCommandList))
372   Возвращает false
374 Если (bStopRequested)
376   Возвращает false
378 Если (!DeviceThread_ConfigureAnc(InCommandList))
380   Возвращает false
382 Если (bStopRequested)
384   Возвращает false
386 Если (!DeviceThread_ConfigureAudio(InCommandList))
388   Возвращает false
390 Если (bStopRequested)
392   Возвращает false
394 Возвращает true
```

<a id="sym-423908"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_ConfigureVideo

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 397 · function

```
bool AJA::Private::ChannelThreadBase::DeviceThread_ConfigureVideo(DeviceConnection::CommandList & InCommandList)
```

AST · строки 397–500

```
399 Записывает в VideoBufferSize значение 0
400 Записывает в VideoFormat значение NTV2_FORMAT_UNKNOWN
402 Объявляет — bool bValidInput = UseVideo() && IsInput() && GetOptions().CallbackInterface != nullptr && Channel != NTV2_CHANNEL_INVALID;
403 Объявляет — bool bValidOutput = UseVideo() && IsOutput() && GetOptions().CallbackInterface != nullptr && Channel != NTV2_CHANNEL_INVALID;
404 Объявляет — bool bValidKey = !UseKey() || (KeyChannel != NTV2_CHANNEL_INVALID);
406 Если ((bValidInput || bValidOutput) && bValidKey)
408   Если (IsInput())
410     Объявляет — std::string FailureReason;
411     Если (!Helpers::GetInputVideoFormat(Device->GetCard(), GetOptions().TransportType, Channel, InputSource, DesiredVideoFormat, VideoFormat, false, FailureReason))
413       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Initialization of the input failed for channel %d on device '%s'. '%s'", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str(), FailureReason.c_str())
414       Возвращает false
417   Иначе
419     Вызывает assert(IsOutput())
421     Записывает в VideoFormat значение DesiredVideoFormat
422     Если (VideoFormat == NTV2_FORMAT_UNKNOWN)
424       Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: Unknown video format for output channel %d on device '%s'.\n", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
425       Возвращает false
429   Если (!::NTV2DeviceCanDoVideoFormat(Device->GetCard()->GetDeviceID(), VideoFormat))
431     Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: The device '%s' doesn't support the video format '%s'.\n", GetDevice().GetDisplayName().c_str(), ::NTV2VideoFormatToString(VideoFormat).c_str())
432     Возвращает false
436   Объявляет — NTV2FrameBufferFormat PixelFormat = Helpers::ConvertPixelFormatToFrameBufferFormat(GetOptions().PixelFormat);
438   Если (!::NTV2DeviceCanDoFrameBufferFormat(Device->GetCard()->GetDeviceID(), PixelFormat))
440     Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: The device '%s' doesn't support the pixel format '%s'.\n", GetDevice().GetDisplayName().c_str(), ::NTV2FrameBufferFormatToString(PixelFormat).c_str())
441     Возвращает false
444   Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(GetOptions().TransportType);
446   Объявляет — const NTV2HDRXferChars ETOF = Helpers::ConvertToAjaHDRXferChars(GetOptions().HDROptions.EOTF);
447   Объявляет — const NTV2HDRColorimetry Colorimetry = Helpers::ConvertToAjaHDRColorimetry(GetOptions().HDROptions.Gamut);
448   Объявляет — const NTV2HDRLuminance Luminance = Helpers::ConvertToAjaHDRLuminance(GetOptions().HDROptions.Luminance);
450   Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
452     Вызывает AJA_CHECK(Device->GetCard()->SetFrameBufferFormat(NTV2Channel(int32_t(Channel) + ChannelIndex), PixelFormat, AJA_RETAIL_DEFAULT, ETOF, Colorimetry, Luminance))
456   Если (IsOutput())
458     Объявляет — NTV2Channel SyncChannel = NTV2_CHANNEL1;
459     Если (GetOptions().OutputReferenceType == AJA::EAJAReferenceType::EAJA_REFERENCETYPE_INPUT)
461       Если (GetOptions().SynchronizeChannelIndex > NTV2_MAX_NUM_CHANNELS || GetOptions().SynchronizeChannelIndex < 1)
463         Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: The synchronization port index '%d' is invalid.\n", GetOptions().SynchronizeChannelIndex)
464         Возвращает false
466       Иначе
468         Записывает в SyncChannel значение (NTV2Channel)(Options.SynchronizeChannelIndex - 1)
472     Если (!InCommandList.RegisterReference(GetOptions().OutputReferenceType, SyncChannel))
474       Возвращает false
477     Записывает в bRegisteredReference значение true
481   Объявляет — NTV2VANCMode VancMode(NTV2_VANCMODE_INVALID);
482   Вызывает GetDevice().GetVANCMode(VancMode)
483   Объявляет — NTV2Standard Standard = ::GetNTV2StandardFromVideoFormat(VideoFormat);
485   Записывает в VideoBufferSize значение ::GetVideoWriteSize(VideoFormat, PixelFormat, VancMode)
486   Записывает в FormatDescriptor значение NTV2FormatDescriptor(Standard, PixelFormat)
488   Если (!ChannelThread_ConfigureRouting(InCommandList, PixelFormat))
490     Возвращает false
493 Иначе
495   Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureVideo: Invalid video options for channel %d on device '%s'.", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
496   Возвращает false
499 Возвращает true
```

<a id="sym-423909"></a>

## AJA::Private::ChannelThreadBase::ChannelThread_ConfigureRouting

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 503 · function

```
bool AJA::Private::ChannelThreadBase::ChannelThread_ConfigureRouting(DeviceConnection::CommandList & InCommandList,NTV2FrameBufferFormat InPixelFormat)
```

AST · строки 503–617

```
505 Если (IsInput())
507   Если (!InCommandList.IsChannelConnect(Channel))
509     Если (Helpers::IsSdiTransport(GetOptions().TransportType))
511       Объявляет — const bool bIsSignalRgb = false;
512       Объявляет — const bool bWillUseKey = false;
513       Вызывает Helpers::RouteSdiSignal(GetDevicePtr(), GetOptions().TransportType, Channel, VideoFormat, InPixelFormat, IsInput(), bIsSignalRgb, bWillUseKey)
515     Иначе
515       Если (Helpers::IsHdmiTransport(GetOptions().TransportType))
517         Объявляет — constexpr bool bIsInput = true;
518         Вызывает Helpers::RouteHdmiSignal(GetDevicePtr(), GetOptions().TransportType, InputSource, Channel, InPixelFormat, bIsInput)
520     Вызывает InCommandList.SetChannelConnected(Channel, true)
521     Записывает в bConnectedChannel значение true
524 Иначе
526   Вызывает AJA_CHECK(IsOutput())
528   Если (Helpers::IsSdiTransport(GetOptions().TransportType))
530     Если (!Helpers::SetSDIOutLevelAtoLevelBConversion(Device->GetCard(), GetOptions().TransportType, Channel, VideoFormat, GetOptions().bConvertOutputLevelAToB))
532       Если (GetOptions().bConvertOutputLevelAToB)
534         Вызывает UE_LOGF(LogAjaCore, Warning, "ConfigureVideo: Can't convert level A to B for channel %d on device '%s'.", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
538     Если (!InCommandList.IsChannelConnect(Channel))
540       Объявляет — const bool bIsSignalRgb = false;
541       Вызывает Helpers::RouteSdiSignal(GetDevicePtr(), GetOptions().TransportType, Channel, VideoFormat, InPixelFormat, IsInput(), bIsSignalRgb, UseKey())
543       Вызывает InCommandList.SetChannelConnected(Channel, true)
544       Записывает в bConnectedChannel значение true
547     Объявляет — const NTV2Standard OutputStandard = ::GetNTV2StandardFromVideoFormat(VideoFormat);
548     Вызывает AJA_CHECK(GetDevice().SetSDIOutputStandard(Channel, OutputStandard))
550     Если (UseKey())
552       Записывает в bConnectedChannel значение false
553       Объявляет — constexpr bool bAsOwner = true;
554       Объявляет — constexpr bool bAsGenlock = false;
556       Если (!InCommandList.RegisterChannel(GetOptions().TransportType, KeySource, KeyChannel, IsInput(), bAsGenlock, bConnectedChannel, ETimecodeFormat::TCF_None, GetOptions().PixelFormat, DesiredVideoFormat, Options.HDROptions, bAsOwner, Options.bAutoDetectFormat))
558         Возвращает false
560       Записывает в bRegisteredKeyChannel значение true
562       Если (!InCommandList.IsChannelConnect(KeyChannel))
564         Если (!Helpers::SetSDIOutLevelAtoLevelBConversion(Device->GetCard(), GetOptions().TransportType, KeyChannel, VideoFormat, GetOptions().bConvertOutputLevelAToB))
566           Если (GetOptions().bConvertOutputLevelAToB)
568             Вызывает UE_LOGF(LogAjaCore, Warning, "ConfigureVideo: Can't convert level A to B on key for channel %d on device '%s'.", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
571         Вызывает Helpers::RouteKeySignal(Device->GetCard(), GetOptions().TransportType, Channel, KeyChannel, InPixelFormat, false)
573         Вызывает InCommandList.SetChannelConnected(KeyChannel, true)
574         Записывает в bConnectedKeyChannel значение true
578   Иначе
580     Если (!InCommandList.IsChannelConnect(Channel))
582       Объявляет — const bool bIsSignalRgb = false;
583       Объявляет — constexpr bool bIsInput = true;
584       Вызывает Helpers::RouteHdmiSignal(GetDevicePtr(), GetOptions().TransportType, InputSource, Channel, InPixelFormat, bIsInput)
586       Вызывает InCommandList.SetChannelConnected(Channel, true)
587       Записывает в bConnectedChannel значение true
590     Объявляет — const NTV2Standard OutputStandard = ::GetNTV2StandardFromVideoFormat(VideoFormat);
591     Вызывает AJA_CHECK(GetDevice().SetHDMIOutVideoStandard(OutputStandard))
593     Если (UseKey())
595       Объявляет — const bool bUseKeyConnectedChannel = false;
596       Объявляет — constexpr bool bAsOwner = true;
597       Объявляет — constexpr bool bAsGenlock = false;
599       Если (!InCommandList.RegisterChannel(GetOptions().TransportType, KeySource, KeyChannel, IsInput(), bAsGenlock, bUseKeyConnectedChannel, ETimecodeFormat::TCF_None, GetOptions().PixelFormat, DesiredVideoFormat, Options.HDROptions, bAsOwner, Options.bAutoDetectFormat))
601         Возвращает false
603       Записывает в bRegisteredKeyChannel значение true
605       Если (!InCommandList.IsChannelConnect(KeyChannel))
607         Вызывает Helpers::RouteKeySignal(Device->GetCard(), GetOptions().TransportType, Channel, KeyChannel, InPixelFormat, false)
609         Вызывает InCommandList.SetChannelConnected(KeyChannel, true)
610         Записывает в bConnectedKeyChannel значение true
616 Возвращает true
```

<a id="sym-423910"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAnc

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 619 · function

```
bool AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAnc(DeviceConnection::CommandList & InCommandList)
```

AST · строки 619–646

```
621 Записывает в AncBufferSize значение 0
622 Записывает в AncF2BufferSize значение 0
625 Если (UseAncillary() || UseAncillaryField2())
627   Объявляет — bool bSupportAnc = ::NTV2DeviceCanDoCustomAnc(GetDevice().GetDeviceID());
628   Если (!bSupportAnc)
630     Вызывает UE_LOGF(LogAjaCore, Warning, "ConfigureAncillary: Device doesn't support Anc.\n")
631     Записывает в Options.bUseAncillary значение false
635 Объявляет — const uint32_t NTV2_ANCSIZE_MAX = 0x2000;
636 Если (UseAncillary())
638   Записывает в AncBufferSize значение NTV2_ANCSIZE_MAX
640 Если (UseAncillaryField2())
642   Записывает в AncF2BufferSize значение NTV2_ANCSIZE_MAX
645 Возвращает true
```

<a id="sym-423911"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAudio

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 648 · function

```
bool AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAudio(DeviceConnection::CommandList & InCommandList)
```

AST · строки 648–717

```
650 Записывает в AudioBufferSize значение 0
652 Если (UseAudio() && GetOptions().CallbackInterface != nullptr)
654   Записывает в AudioSystem значение NTV2InputSourceToAudioSystem(InputSource)
655   Если (NTV2_IS_VALID_AUDIO_SYSTEM(AudioSystem) == false)
657     Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureAudio: Could not get valid AudioSystem from InputSource %d for channel %d on device %s.", uint32_t(InputSource), uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
658     Возвращает false
661 Иначе
663   Если (UseAudio())
665     Вызывает UE_LOGF(LogAjaCore, Error, "ConfigureAudio: Invalid audio options for channel %d on device %s.", uint32_t(Channel) + 1, GetDevice().GetDisplayName().c_str())
666     Возвращает false
670 Если (NTV2_IS_VALID_AUDIO_SYSTEM(AudioSystem))
672   Объявляет — CNTV2Card& Card = GetDevice();
674   Если (IsInput())
677     Вызывает Card.SetAudioSystemInputSource(AudioSystem, NTV2_AUDIO_EMBEDDED, ::NTV2ChannelToEmbeddedAudioInput(Channel))
680   Объявляет — ULWord MaxNumOfChannels = ::NTV2DeviceGetMaxAudioChannels(Card.GetDeviceID());
681   Объявляет — ULWord NumberOfAudioChannel = GetOptions().NumberOfAudioChannel;
685   Если (NTV2_IS_4K_4096_VIDEO_FORMAT(VideoFormat) && (MaxNumOfChannels > 8))
687     Записывает в MaxNumOfChannels значение 8
690   Если (NumberOfAudioChannel > MaxNumOfChannels)
692     Записывает в NumberOfAudioChannel значение MaxNumOfChannels
693     Вызывает UE_LOGF(LogAjaCore, Warning, "ConfigureAudio: Changed number of audio channel to %d.\n", NumberOfAudioChannel)
696   Вызывает Card.SetNumberAudioChannels(NumberOfAudioChannel, AudioSystem)
699   Вызывает Card.SetAudioBufferSize(NTV2_AUDIO_BUFFER_BIG, AudioSystem)
701   Если (IsOutput())
704     Если (::NTV2DeviceGetNumAudioSystems(Card.GetDeviceID()) > 1)
706       Вызывает Card.SetSDIOutputAudioSystem(Channel, AudioSystem)
710   Вызывает Card.SetAudioLoopBack(NTV2_AUDIO_LOOPBACK_OFF, AudioSystem)
712   Объявляет — const uint32_t NTV2_AUDIOSIZE_MAX = (4 * 1024 * 1024);
713   Записывает в AudioBufferSize значение NTV2_AUDIOSIZE_MAX
716 Возвращает true
```

<a id="sym-423912"></a>

## AJA::Private::ChannelThreadBase::StaticThread

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 719 · function

```
void AJA::Private::ChannelThreadBase::StaticThread(AJAThread * pThread,void * pContext)
```

AST · строки 719–730

```
721 Объявляет — ChannelThreadBase* Channel = reinterpret_cast<ChannelThreadBase*>(pContext);
722 Если (Channel->GetOptions().bUseAutoCirculating)
724   Вызывает Channel->Thread_AutoCirculateLoop()
726 Иначе
728   Вызывает Channel->Thread_PingPongLoop()
```

<a id="sym-423913"></a>

## AJA::Private::ChannelThreadBase::BurnTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 732 · function

```
void AJA::Private::ChannelThreadBase::BurnTimecode(const AJA::FTimecode & InTimecode,uint8_t * InVideoBuffer)
```

AST · строки 732–745

```
734 Если (TimecodeBurner)
736   Объявляет — const TimecodeFormat TcFormat = Helpers::ConvertToTimecodeFormat(VideoFormat);
737   Объявляет — CRP188 FrameRP188Info(InTimecode.Frames, InTimecode.Seconds, InTimecode.Minutes, InTimecode.Hours, TcFormat);
739   Объявляет — std::string TimeCodeString;
740   Вызывает FrameRP188Info.GetRP188Str(TimeCodeString)
742   Объявляет — char* pVideoBuffer = reinterpret_cast<char*>(InVideoBuffer + FormatDescriptor.firstActiveLine * FormatDescriptor.linePitch * 4);
743   Вызывает TimecodeBurner->BurnTimeCode(pVideoBuffer, TimeCodeString.c_str(), GetOptions().BurnTimecodePercentY)
```

<a id="sym-423914"></a>

## AJA::Private::ChannelThreadBase::BurnTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.cpp, строка 747 · function

```
void AJA::Private::ChannelThreadBase::BurnTimecode(const AJA::FTimecode & InTimecode,const AJA::FTimecode & InTimecode2,uint8_t * InVideoBuffer)
```

AST · строки 747–766

```
749 Если (TimecodeBurner)
751   Объявляет — const TimecodeFormat TcFormat = Helpers::ConvertToTimecodeFormat(VideoFormat);
752   Объявляет — CRP188 FrameRP188Info(InTimecode.Frames, InTimecode.Seconds, InTimecode.Minutes, InTimecode.Hours, TcFormat);
754   Объявляет — CRP188 FrameRP188Info2(InTimecode2.Frames, InTimecode2.Seconds, InTimecode2.Minutes, InTimecode2.Hours, TcFormat);
756   Объявляет — std::string TimeCodeString;
757   Вызывает FrameRP188Info.GetRP188Str(TimeCodeString)
758   Объявляет — std::string TimeCodeString2;
759   Вызывает FrameRP188Info2.GetRP188Str(TimeCodeString2)
761   Объявляет — char* pVideoBuffer = reinterpret_cast<char*>(InVideoBuffer + FormatDescriptor.firstActiveLine * FormatDescriptor.linePitch * 4);
762   Вызывает TimecodeBurner->BurnTimeCode(pVideoBuffer, TimeCodeString, GetOptions().BurnTimecodePercentY)
764   Вызывает TimecodeBurner->BurnTimeCode(pVideoBuffer, TimeCodeString2, 20)
```

<a id="sym-423915"></a>

## AJA::Private::IOChannelInitialize_DeviceCommand::IOChannelInitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 23 · prototype

```
AJA::Private::IOChannelInitialize_DeviceCommand::IOChannelInitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<ChannelThreadBase> & InChannel)
```

[Разбор связанной реализации](symbols-0424.md#sym-423894)

<a id="sym-423916"></a>

## AJA::Private::IOChannelInitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 25 · prototype

```
void AJA::Private::IOChannelInitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423895)

<a id="sym-423917"></a>

## AJA::Private::IOChannelUninitialize_DeviceCommand::IOChannelUninitialize_DeviceCommand

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 34 · prototype

```
AJA::Private::IOChannelUninitialize_DeviceCommand::IOChannelUninitialize_DeviceCommand(const std::shared_ptr<DeviceConnection> & InConnection,const std::weak_ptr<ChannelThreadBase> & InChannel,TPromise<void> InCompletionPromise={})
```

[Разбор связанной реализации](symbols-0424.md#sym-423896)

<a id="sym-423918"></a>

## AJA::Private::IOChannelUninitialize_DeviceCommand::Execute

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 36 · prototype

```
void AJA::Private::IOChannelUninitialize_DeviceCommand::Execute(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423897)

<a id="sym-423919"></a>

## AJA::Private::ChannelThreadBase::ChannelThreadBase

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 53 · prototype

```
AJA::Private::ChannelThreadBase::ChannelThreadBase()
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-423920"></a>

## AJA::Private::ChannelThreadBase::ChannelThreadBase

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 54 · prototype

```
AJA::Private::ChannelThreadBase::ChannelThreadBase(const ChannelThreadBase &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-423921"></a>

## AJA::Private::ChannelThreadBase::operator =

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 55 · prototype

```
ChannelThreadBase & AJA::Private::ChannelThreadBase::operator =(const ChannelThreadBase &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-423922"></a>

## AJA::Private::ChannelThreadBase::ChannelThreadBase

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 57 · prototype

```
AJA::Private::ChannelThreadBase::ChannelThreadBase(const AJADeviceOptions & InDevice,const AJAInputOutputChannelOptions & InOptions)
```

[Разбор связанной реализации](symbols-0424.md#sym-423898)

<a id="sym-423923"></a>

## AJA::Private::ChannelThreadBase::~ChannelThreadBase

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 58 · prototype

```
AJA::Private::ChannelThreadBase::~ChannelThreadBase()
```

[Разбор связанной реализации](symbols-0424.md#sym-423899)

<a id="sym-423924"></a>

## AJA::Private::ChannelThreadBase::CanInitialize

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 60 · prototype

```
bool AJA::Private::ChannelThreadBase::CanInitialize() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423901)

<a id="sym-423925"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_Initialize

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 61 · prototype

```
bool AJA::Private::ChannelThreadBase::DeviceThread_Initialize(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423902)

<a id="sym-423926"></a>

## AJA::Private::ChannelThreadBase::Uninitialize

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 62 · prototype

```
void AJA::Private::ChannelThreadBase::Uninitialize()
```

[Разбор связанной реализации](symbols-0424.md#sym-423903)

<a id="sym-423927"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_Destroy

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 63 · prototype

```
void AJA::Private::ChannelThreadBase::DeviceThread_Destroy(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423904)

<a id="sym-423928"></a>

## AJA::Private::ChannelThreadBase::GetOptions

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 66 · function

```
const AJAInputOutputChannelOptions & AJA::Private::ChannelThreadBase::GetOptions() const
```

Границы Ctags · строки 66–66

```
66 Возвращает Options
```

<a id="sym-423929"></a>

## AJA::Private::ChannelThreadBase::GetDevice

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 69 · function

```
CNTV2Card & AJA::Private::ChannelThreadBase::GetDevice() const
```

Границы Ctags · строки 69–69

```
69 Возвращает *Device->GetCard()
```

<a id="sym-423930"></a>

## AJA::Private::ChannelThreadBase::GetDevicePtr

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 70 · function

```
CNTV2Card * AJA::Private::ChannelThreadBase::GetDevicePtr() const
```

Возвращает результат Device->GetCard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Device->GetCard()
```

<a id="sym-423931"></a>

## AJA::Private::ChannelThreadBase::GetCurrentAutoCirculateStatus

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 72 · prototype

```
AUTOCIRCULATE_STATUS AJA::Private::ChannelThreadBase::GetCurrentAutoCirculateStatus() const
```

[Разбор связанной реализации](symbols-0424.md#sym-423900)

<a id="sym-423932"></a>

## AJA::Private::ChannelThreadBase::IsInput

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 74 · function

```
bool AJA::Private::ChannelThreadBase::IsInput() const
```

AST · строки 74–74

```
74 Возвращает !IsOutput()
```

<a id="sym-423933"></a>

## AJA::Private::ChannelThreadBase::IsOutput

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 75 · function

```
bool AJA::Private::ChannelThreadBase::IsOutput() const
```

AST · строки 75–75

```
75 Возвращает Options.bOutput
```

<a id="sym-423934"></a>

## AJA::Private::ChannelThreadBase::UseAudio

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 77 · function

```
bool AJA::Private::ChannelThreadBase::UseAudio() const
```

AST · строки 77–77

```
77 Возвращает Options.bUseAudio
```

<a id="sym-423935"></a>

## AJA::Private::ChannelThreadBase::UseVideo

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 78 · function

```
bool AJA::Private::ChannelThreadBase::UseVideo() const
```

AST · строки 78–78

```
78 Возвращает Options.bUseVideo
```

<a id="sym-423936"></a>

## AJA::Private::ChannelThreadBase::UseAncillary

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 79 · function

```
bool AJA::Private::ChannelThreadBase::UseAncillary() const
```

AST · строки 79–79

```
79 Возвращает Options.bUseAncillary
```

<a id="sym-423937"></a>

## AJA::Private::ChannelThreadBase::UseAncillaryField2

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 80 · function

```
bool AJA::Private::ChannelThreadBase::UseAncillaryField2() const
```

AST · строки 80–80

```
80 Возвращает UseAncillary() && !::IsProgressiveTransport(DesiredVideoFormat)
```

<a id="sym-423938"></a>

## AJA::Private::ChannelThreadBase::UseKey

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 82 · function

```
bool AJA::Private::ChannelThreadBase::UseKey() const
```

AST · строки 82–82

```
82 Возвращает Options.bUseKey
```

<a id="sym-423939"></a>

## AJA::Private::ChannelThreadBase::UseTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 83 · function

```
bool AJA::Private::ChannelThreadBase::UseTimecode() const
```

Результат определяет оператор != для левого операнда Options.TimecodeFormat и правого операнда ETimecodeFormat::TCF_None.

AST · строки 83–83

```
83 Возвращает Options.TimecodeFormat != ETimecodeFormat::TCF_None
```

<a id="sym-423940"></a>

## AJA::Private::ChannelThreadBase::ChannelThread_Initialization

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 120 · prototype

```
bool AJA::Private::ChannelThreadBase::ChannelThread_Initialization(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423906)

<a id="sym-423941"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_Configure

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 121 · prototype

```
bool AJA::Private::ChannelThreadBase::DeviceThread_Configure(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423907)

<a id="sym-423942"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAnc

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 122 · prototype

```
bool AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAnc(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423910)

<a id="sym-423943"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAudio

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 123 · prototype

```
bool AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAudio(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423911)

<a id="sym-423944"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_ConfigureVideo

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 124 · prototype

```
bool AJA::Private::ChannelThreadBase::DeviceThread_ConfigureVideo(DeviceConnection::CommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0424.md#sym-423908)

<a id="sym-423945"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAutoCirculate

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 126 · prototype

```
bool AJA::Private::ChannelThreadBase::DeviceThread_ConfigureAutoCirculate(DeviceConnection::CommandList & InCommandList)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-423946"></a>

## AJA::Private::ChannelThreadBase::DeviceThread_ConfigurePingPong

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 127 · prototype

```
bool AJA::Private::ChannelThreadBase::DeviceThread_ConfigurePingPong(DeviceConnection::CommandList & InCommandList)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-423947"></a>

## AJA::Private::ChannelThreadBase::Thread_AutoCirculateLoop

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 129 · prototype

```
void AJA::Private::ChannelThreadBase::Thread_AutoCirculateLoop()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-423948"></a>

## AJA::Private::ChannelThreadBase::Thread_PingPongLoop

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 130 · prototype

```
void AJA::Private::ChannelThreadBase::Thread_PingPongLoop()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-423949"></a>

## AJA::Private::ChannelThreadBase::Thread_OnInitializationCompleted

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 132 · prototype

```
void AJA::Private::ChannelThreadBase::Thread_OnInitializationCompleted(bool bSucceed)
```

[Разбор связанной реализации](symbols-0424.md#sym-423905)

<a id="sym-423950"></a>

## AJA::Private::ChannelThreadBase::BurnTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 135 · prototype

```
void AJA::Private::ChannelThreadBase::BurnTimecode(const AJA::FTimecode & InTimecode,uint8_t * InVideoBuffer)
```

[Разбор связанной реализации](symbols-0424.md#sym-423913)

Комментарий исходника

```
Encode timecode onto a video buffer.
```

<a id="sym-423951"></a>

## AJA::Private::ChannelThreadBase::BurnTimecode

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 137 · prototype

```
void AJA::Private::ChannelThreadBase::BurnTimecode(const AJA::FTimecode & InTimecode,const AJA::FTimecode & InTimecode2,uint8_t * InVideoBuffer)
```

[Разбор связанной реализации](symbols-0424.md#sym-423914)

Комментарий исходника

```
Burn two timecodes on the frame (Used for interlace debugging to identify the timecode of the two frames that make up an output frame.)
```

<a id="sym-423952"></a>

## AJA::Private::ChannelThreadBase::StaticThread

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 140 · prototype

```
void AJA::Private::ChannelThreadBase::StaticThread(AJAThread * pThread,void * pContext)
```

[Разбор связанной реализации](symbols-0424.md#sym-423912)

<a id="sym-423953"></a>

## AJA::Private::ChannelThreadBase::ChannelThread_ConfigureRouting

Plugins/Media/AjaMedia/Source/Aja/Private/ChannelBase.h, строка 141 · prototype

```
bool AJA::Private::ChannelThreadBase::ChannelThread_ConfigureRouting(DeviceConnection::CommandList & InCommandList,NTV2FrameBufferFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0424.md#sym-423909)

<a id="sym-423954"></a>

## AJA::Private::DeviceCache::GetDevice

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 18 · function

```
std::shared_ptr<DeviceConnection> AJA::Private::DeviceCache::GetDevice(const AJADeviceOptions & InDeviceOption)
```

AST · строки 18–38

```
20 Если (InDeviceOption.DeviceIndex >= MaxNumberOfDevice || InDeviceOption.DeviceIndex < 0)
22   Вызывает UE_LOGF(LogAjaCore, Error, "DeviceCache: The device index '%d' is invalid.\n", InDeviceOption.DeviceIndex)
23   Возвращает std::shared_ptr<DeviceConnection>()
27 Объявляет — AJAAutoLock AutoLock(&Cache.Lock);
29 Объявляет — auto Result = Cache.DeviceInstance[InDeviceOption.DeviceIndex].lock();
30 Если (!Result)
32   Вызывает Result.reset(new DeviceConnection(InDeviceOption))
33   Записывает в Cache.DeviceInstance[InDeviceOption.DeviceIndex] значение Result
36 Возвращает Result
```

<a id="sym-423955"></a>

## AJA::Private::DeviceCache::RemoveDevice

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 40 · function

```
void AJA::Private::DeviceCache::RemoveDevice(const std::shared_ptr<DeviceConnection> & InDevice)
```

AST · строки 40–46

```
42 Если (InDevice)
44   Вызывает Cache.DeviceInstance[InDevice->DeviceOption.DeviceIndex].reset()
```

<a id="sym-423956"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::SyncThreadInfoThread

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 50 · function

```
AJA::Private::DeviceConnection::SyncThreadInfoThread::SyncThreadInfoThread(DeviceConnection * InDeviceConnection,ChannelInfo * InChannelInfo)
```

Границы Ctags · строки 50–54

```
53 Пустое тело функции.
```

<a id="sym-423957"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::WaitForVerticalInterrupt

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 56 · function

```
bool AJA::Private::DeviceConnection::SyncThreadInfoThread::WaitForVerticalInterrupt(DeviceConnection * InDeviceConnection,ChannelInfo * InChannelInfo,uint32 & OutSyncCount)
```

Границы Ctags · строки 56–89

```
58 Вызывает assert(InDeviceConnection)
59 Вызывает assert(InChannelInfo)
61 Объявляет — bool bResult = true;
63 Если (InChannelInfo->RefCounter > 0)
65   Объявляет — ULWord BeforeCount, AfterCount = 0;
66   Объявляет — bool bFirstCountValid, bSecondCountValid = false;
67   Если (InChannelInfo->bIsInput)
69     Тело цикла — do
71       Записывает в bFirstCountValid значение InDeviceConnection->GetCard()->GetInputVerticalInterruptCount(BeforeCount, InChannelInfo->Channel)
72       Записывает в bResult значение InDeviceConnection->GetCard()->WaitForInputVerticalInterrupt(InChannelInfo->Channel)
73       Записывает в bSecondCountValid значение InDeviceConnection->GetCard()->GetInputVerticalInterruptCount(AfterCount, InChannelInfo->Channel)
69     Условие продолжения — (bFirstCountValid && bSecondCountValid && BeforeCount == AfterCount && bResult)
76   Иначе
78     Тело цикла — do
80       Записывает в bFirstCountValid значение InDeviceConnection->GetCard()->GetOutputVerticalInterruptCount(BeforeCount, InChannelInfo->Channel)
81       Записывает в bResult значение InDeviceConnection->GetCard()->WaitForOutputVerticalInterrupt(InChannelInfo->Channel)
82       Записывает в bSecondCountValid значение InDeviceConnection->GetCard()->GetOutputVerticalInterruptCount(AfterCount, InChannelInfo->Channel)
78     Условие продолжения — (bFirstCountValid && bSecondCountValid && BeforeCount == AfterCount && bResult)
85   Записывает в OutSyncCount значение AfterCount
88 Возвращает bResult
```

<a id="sym-423958"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::IsCurrentField

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 91 · function

```
bool AJA::Private::DeviceConnection::SyncThreadInfoThread::IsCurrentField(DeviceConnection * InDeviceConnection,ChannelInfo * InChannelInfo,NTV2FieldID InFieldId)
```

Границы Ctags · строки 91–111

```
93 Вызывает assert(InDeviceConnection)
94 Вызывает assert(InChannelInfo)
96 Объявляет — bool bResult = false;
98 Если (InChannelInfo->RefCounter > 0)
100   Если (InChannelInfo->bIsInput)
102     Записывает в bResult значение Helpers::IsCurrentInputField(InDeviceConnection->GetCard(), InChannelInfo->Channel, InFieldId)
104   Иначе
106     Записывает в bResult значение Helpers::IsCurrentOutputField(InDeviceConnection->GetCard(), InChannelInfo->Channel, InFieldId)
110 Возвращает bResult
```

<a id="sym-423959"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::Wait_ExternalThread

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 113 · function

```
bool AJA::Private::DeviceConnection::SyncThreadInfoThread::Wait_ExternalThread()
```

Границы Ctags · строки 113–119

```
115 Объявляет — using namespace std::chrono_literals;
116 Объявляет — std::unique_lock<std::mutex> LockGuard(SyncMutex);
117 Объявляет — bool bResult = SyncCondition.wait_for(LockGuard, 50ms) == std::cv_status::no_timeout && bWaitResult;
118 Возвращает bResult
```

<a id="sym-423960"></a>

## AJA::Private::DeviceConnection::SyncThreadInfoThread::ThreadLoop

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 121 · function

```
bool AJA::Private::DeviceConnection::SyncThreadInfoThread::ThreadLoop()
```

Границы Ctags · строки 121–131

```
124 Объявляет — uint32 NewSyncCount = 0;
125 Записывает в bWaitResult значение WaitForVerticalInterrupt(DeviceConnectionPtr, ChannelInfoPtr, NewSyncCount)
126 Вызывает SyncCondition.notify_all()
128 Вызывает OnVerticalInterruptDelegate.Broadcast(NewSyncCount)
130 Возвращает true
```

<a id="sym-423961"></a>

## AJA::Private::DeviceConnection::WaitForInputInfo::WaitForInput

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 135 · function

```
bool AJA::Private::DeviceConnection::WaitForInputInfo::WaitForInput()
```

Границы Ctags · строки 135–140

```
137 Объявляет — using namespace std::chrono_literals;
138 Объявляет — std::unique_lock<std::mutex> LockGuard(SyncMutex);
139 Возвращает SyncCondition.wait_for(LockGuard, 50ms) == std::cv_status::no_timeout
```

<a id="sym-423962"></a>

## AJA::Private::DeviceConnection::WaitForInputInfo::NotifyAll

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 142 · function

```
void AJA::Private::DeviceConnection::WaitForInputInfo::NotifyAll()
```

Передаёт управление SyncCondition.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 142–145

```
144 Вызывает SyncCondition.notify_all()
```

<a id="sym-423963"></a>

## AJA::Private::DeviceConnection::ChannelInfo::ChannelInfo

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 149 · function

```
AJA::Private::DeviceConnection::ChannelInfo::ChannelInfo()
```

Границы Ctags · строки 149–162

```
161 Пустое тело функции.
```

<a id="sym-423964"></a>

## AJA::Private::DeviceConnection::CommandList::CommandList

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 166 · function

```
AJA::Private::DeviceConnection::CommandList::CommandList(DeviceConnection & InConnection)
```

Границы Ctags · строки 166–168

```
168 Пустое тело функции.
```

<a id="sym-423965"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 170 · function

```
bool AJA::Private::DeviceConnection::CommandList::RegisterChannel(ETransportType InTransportType,NTV2InputSource InInputSource,NTV2Channel InChannel,bool bInAsInput,bool bInAsGenlock,bool bConnectChannel,ETimecodeFormat InTimecodeFormat,EPixelFormat InUEPixelFormat,NTV2VideoFormat InDesiredInputFormat,bool bInAsOwner,bool bInIsAutoDetected)
```

Границы Ctags · строки 170–174

```
172 Объявляет — FAjaHDROptions UnusedOptions;
173 Возвращает RegisterChannel(InTransportType, InInputSource, InChannel, bInAsInput, bInAsGenlock, bConnectChannel, InTimecodeFormat, InUEPixelFormat, InDesiredInputFormat, UnusedOptions, bInAsOwner, bInIsAutoDetected)
```

<a id="sym-423966"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 176 · function

```
bool AJA::Private::DeviceConnection::CommandList::RegisterChannel(ETransportType InTransportType,NTV2InputSource InInputSource,NTV2Channel InChannel,bool bInIsInput,bool bInAsGenlock,bool bConnectChannel,ETimecodeFormat InTimecodeFormat,EPixelFormat InUEPixelFormat,NTV2VideoFormat InDesiredInputFormat,FAjaHDROptions & InOutHDROptions,bool bInAsOwner,bool bInIsAutoDetected)
```

Границы Ctags · строки 176–353

```
178 Объявляет — AJAAutoLock Lock(&Connection.ChannelLock);
180 Объявляет — std::vector<ChannelInfo*>& ConnectionChannelInfos = Connection.ChannelInfos;
182 Если (!Connection.Lock_IsInitialize() && !Connection.Lock_Initialize())
184   Возвращает false
188 Объявляет — bool bResult = true;
189 Объявляет — NTV2VideoFormat VideoFormat = NTV2_FORMAT_UNKNOWN;
190 Объявляет — auto FoundIterator = std::find_if(std::begin(ConnectionChannelInfos), std::end(ConnectionChannelInfos), [=](const ChannelInfo* Other) { return Other->Channel == InChannel; });
191 Объявляет — bool bReinitialize = FoundIterator != std::end(ConnectionChannelInfos) && (*FoundIterator)->bIsAutoDetected;
193 Если (FoundIterator == std::end(ConnectionChannelInfos))
195   Записывает в bResult значение Connection.Lock_EnableChannel_SDILinkHelper(Connection.Card, InTransportType, InChannel)
197   Если (bResult)
199     Записывает в bResult значение Connection.Lock_EnableChannel_Helper(Connection.Card, InTransportType, InInputSource, InChannel, bInIsInput, bConnectChannel, bInIsAutoDetected, InTimecodeFormat, InUEPixelFormat, InDesiredInputFormat, VideoFormat, InOutHDROptions)
202   Объявляет — uint32_t NewBaseFrameBufferIndex = InvalidFrameBufferIndex;
203   Если (bResult)
205     Записывает в NewBaseFrameBufferIndex значение Connection.Lock_AcquireBaseFrameIndex(InChannel, VideoFormat)
206     Записывает в bResult значение NewBaseFrameBufferIndex != InvalidFrameBufferIndex
209   Если (bResult)
211     Вызывает Connection.Lock_SubscribeChannel_Helper(Connection.Card, InChannel, bInIsInput)
213     Если (bInIsInput)
215       Вызывает AJA_CHECK(Connection.Card->SetInputFrame(InChannel, NewBaseFrameBufferIndex))
217     Иначе
219       Вызывает AJA_CHECK(Connection.Card->SetOutputFrame(InChannel, NewBaseFrameBufferIndex))
222     Объявляет — ChannelInfo* Info = new ChannelInfo();
223     Записывает в Info->TransportType значение InTransportType
224     Записывает в Info->Channel значение InChannel
225     Записывает в Info->VideoFormat значение VideoFormat
226     Записывает в Info->TimecodeFormat значение InTimecodeFormat
227     Записывает в Info->RefCounter значение 1
228     Записывает в Info->BaseFrameBufferIndex значение NewBaseFrameBufferIndex
229     Записывает в Info->bIsOwned значение bInAsOwner
230     Записывает в Info->bIsInput значение bInIsInput
231     Записывает в Info->bConnected значение bConnectChannel
232     Записывает в Info->bIsAutoDetected значение bInIsAutoDetected
233     Записывает в Info->bGenlockChannel значение bInAsGenlock
236     Вызывает Info->SyncThread.reset(new SyncThreadInfoThread(&Connection, Info))
237     Вызывает Info->SyncThread->SetPriority(AJA_ThreadPriority_High)
238     Вызывает Info->SyncThread->Start()
241     Объявляет — AJAAutoLock AutoLock(&Connection.ChannelInfoLock);
242     Вызывает ConnectionChannelInfos.push_back(Info)
246 Иначе
248   Объявляет — ChannelInfo* FoundChannel = *FoundIterator;
251   Если (bReinitialize || (FoundChannel->bGenlockChannel && !bInAsGenlock))
253     Если (!FoundChannel->bIsAutoDetected && !(FoundChannel->bGenlockChannel && !bInAsGenlock))
255       Вызывает UE_LOGF(LogAjaCore, Warning, "Device: Autodetect reinitialized channel '%d' on device '%s' but the channel was not in autodetect mode.\n" , uint32_t(InChannel) + 1, Connection.Card->GetDisplayName().c_str())
259     Записывает в bResult значение Connection.Lock_EnableChannel_SDILinkHelper(Connection.Card, InTransportType, InChannel)
261     Если (bResult)
263       Записывает в bResult значение Connection.Lock_EnableChannel_Helper(Connection.Card, InTransportType, InInputSource, InChannel, bInIsInput, bConnectChannel, bInIsAutoDetected, InTimecodeFormat, InUEPixelFormat, InDesiredInputFormat, VideoFormat, InOutHDROptions)
267   Если (bResult && FoundChannel->bIsOwned && bInAsOwner)
269     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to enable the channel '%d' on device '%s' as the owner but it was already enabled. Do you already have an '%s' running on the same channel?\n" , uint32_t(InChannel) + 1, Connection.Card->GetDisplayName().c_str() , FoundChannel->bIsInput ? "input" : "output")
272     Записывает в bResult значение false
275   Если (bResult && FoundChannel->TransportType != InTransportType)
277     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to enable the channel '%d' on device '%s' as a '%s' but it was already enabled as a '%s'.\n" , uint32_t(InChannel) + 1 , Connection.Card->GetDisplayName().c_str() , Helpers::TransportTypeToString(InTransportType) , Helpers::TransportTypeToString(FoundChannel->TransportType))
282     Записывает в bResult значение false
285   Если (bResult && FoundChannel->bIsInput != bInIsInput)
287     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to enable the channel '%d' on device '%s' as an '%s' but it was already enabled as an '%s'.\n" , uint32_t(InChannel) + 1 , Connection.Card->GetDisplayName().c_str() , bInIsInput ? "input" : "output" , FoundChannel->bIsInput ? "input" : "output")
292     Записывает в bResult значение false
295   Если (bResult)
297     Объявляет — std::string FailureReason;
298     Если (bInAsGenlock || FoundChannel->bGenlockChannel)
300       Записывает в VideoFormat значение InDesiredInputFormat
302     Иначе
302       Если (!Helpers::GetInputVideoFormat(Connection.Card, InTransportType, InChannel, InInputSource, InDesiredInputFormat, VideoFormat, false, FailureReason))
304         Вызывает UE_LOGF(LogAjaCore, Error, "Device: Initialization of the input failed for channel %d on device %s. %s", uint32_t(InChannel) + 1, Connection.Card->GetDisplayName().c_str(), FailureReason.c_str())
305         Записывает в bResult значение false
308     Если (bResult && !bInIsAutoDetected && VideoFormat != FoundChannel->VideoFormat)
310       Объявляет — const bool bForRetailDisplay = true;
311       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Try to enable with the video format '%s' the channel '%d' on device '%s' that was already enabled with '%s'.\n" , NTV2FrameRateToString(GetNTV2FrameRateFromVideoFormat(VideoFormat), bForRetailDisplay).c_str() , uint32_t(InChannel) + 1, Connection.Card->GetDisplayName().c_str() , NTV2FrameRateToString(GetNTV2FrameRateFromVideoFormat(FoundChannel->VideoFormat), bForRetailDisplay).c_str())
315       Записывает в bResult значение false
319   Если (bResult && FoundChannel->TimecodeFormat != InTimecodeFormat && !bInIsAutoDetected && bInAsGenlock)
321     Вызывает UE_LOGF(LogAjaCore, Warning, "Device: Try to enable the channel '%d' on device '%s' with a timecode format that is not the same as the previous one. Timecode may not be decoded properly.\n" , uint32_t(InChannel) + 1, Connection.Card->GetDisplayName().c_str())
325   Если (bResult)
327     Операция — ++FoundChannel->RefCounter
329     Если (bInAsOwner)
331       Записывает в FoundChannel->bIsOwned значение bInAsOwner
337 Если (bResult && !::NTV2DeviceCanDoMultiFormat(Connection.Card->GetDeviceID()))
339   Объявляет — auto Found = std::find_if(std::begin(Connection.ChannelInfos), std::end(Connection.ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == NTV2_CHANNEL1; });
340   Если (Found == std::end(Connection.ChannelInfos))
343     Вызывает AJA_CHECK(Connection.Card->SetVideoFormat(VideoFormat, AJA_RETAIL_DEFAULT, false, NTV2_CHANNEL1))
347 Если (!bResult && !Connection.Lock_IsInitialize())
349   Вызывает Connection.Lock_UnInitialize()
352 Возвращает bResult
```

<a id="sym-423967"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterChannel::__anonbb071be60102

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 190 · function

```
AJA::Private::DeviceConnection::CommandList::RegisterChannel::__anonbb071be60102(const ChannelInfo* Other)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [=]
190 Возвращает Other->Channel == InChannel
```

<a id="sym-423968"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterChannel::__anonbb071be60202

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 339 · function

```
AJA::Private::DeviceConnection::CommandList::RegisterChannel::__anonbb071be60202(const ChannelInfo* Info)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [=]
339 Возвращает Info->Channel == NTV2_CHANNEL1
```

<a id="sym-423969"></a>

## AJA::Private::DeviceConnection::CommandList::UnregisterChannel

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 355 · function

```
bool AJA::Private::DeviceConnection::CommandList::UnregisterChannel(NTV2Channel InChannel,bool bInAsOwner)
```

Границы Ctags · строки 355–437

```
357 Объявляет — AJAAutoLock Lock(&Connection.ChannelLock);
359 Вызывает assert(Connection.Lock_IsInitialize())
361 Объявляет — std::vector<ChannelInfo*>& ConnectionChannelInfos = Connection.ChannelInfos;
364 Объявляет — auto FoundIterator = std::find_if(std::begin(ConnectionChannelInfos), std::end(ConnectionChannelInfos), [=](const ChannelInfo* Other) { return Other->Channel == InChannel; });
365 Если (FoundIterator == std::end(ConnectionChannelInfos))
367   Вызывает UE_LOGF(LogAjaCore, Error, "Device: Try to unregister the channel '%d' on device '%s' when it's not registered.\n", uint32_t(InChannel) + 1, Connection.Card->GetDisplayName().c_str())
368   Вызывает assert(false)
369   Возвращает false
372 Объявляет — ChannelInfo* FoundChannel = *FoundIterator;
373 Операция — --FoundChannel->RefCounter
374 Если (FoundChannel->RefCounter == 0)
377   Если (FoundChannel->SyncThread)
379     Вызывает FoundChannel->SyncThread->Stop(50)
380     Вызывает FoundChannel->SyncThread.release()
383   Если (Helpers::IsTsiRouting(FoundChannel->TransportType))
385     Вызывает AJA_CHECK(Connection.Card->SetTsiFrameEnable(false, InChannel))
387   Иначе
387     Если (FoundChannel->TransportType == ETransportType::TT_SdiDual)
389       Вызывает AJA_CHECK(Connection.Card->SetSmpte372(false, InChannel))
391     Иначе
391       Если (FoundChannel->TransportType == ETransportType::TT_SdiQuadSQ)
393         Вызывает AJA_CHECK(Connection.Card->Set4kSquaresEnable(false, InChannel))
397   Если (FoundChannel->bIsInput)
399     Вызывает AJA_CHECK(Connection.Card->UnsubscribeInputVerticalEvent(InChannel))
401   Иначе
403     Вызывает AJA_CHECK(Connection.Card->UnsubscribeOutputVerticalEvent(InChannel))
405   Объявляет — const int32_t NumberOfLinkChannel = Helpers::GetNumberOfLinkChannel(FoundChannel->TransportType);
406   Цикл — for (int32_t ChannelIndex = 0; ChannelIndex < NumberOfLinkChannel; ++ChannelIndex)
408     Вызывает AJA_CHECK(Connection.Card->DisableChannel(NTV2Channel(int32_t(InChannel) + ChannelIndex)))
412   Объявляет — AJAAutoLock AutoLock(&Connection.ChannelInfoLock);
413   Вызывает ConnectionChannelInfos.erase(FoundIterator)
415   Операция — delete FoundChannel
417   Если (!Connection.Lock_IsInitialize())
419     Вызывает Connection.Lock_UnInitialize()
422 Иначе
424   Если (Connection.bOutputReferenceSet)
427     Записывает в FoundChannel->bGenlockChannel значение true
430   Если (bInAsOwner)
432     Записывает в FoundChannel->bIsOwned значение false
436 Возвращает true
```

<a id="sym-423970"></a>

## AJA::Private::DeviceConnection::CommandList::UnregisterChannel::__anonbb071be60302

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 364 · function

```
AJA::Private::DeviceConnection::CommandList::UnregisterChannel::__anonbb071be60302(const ChannelInfo* Other)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [=]
364 Возвращает Other->Channel == InChannel
```

<a id="sym-423971"></a>

## AJA::Private::DeviceConnection::CommandList::IsChannelConnect

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 439 · function

```
bool AJA::Private::DeviceConnection::CommandList::IsChannelConnect(NTV2Channel InChannel)
```

Границы Ctags · строки 439–451

```
441 Объявляет — AJAAutoLock Lock(&Connection.ChannelInfoLock);
443 Объявляет — std::vector<ChannelInfo*>& ConnectionChannelInfos = Connection.ChannelInfos;
445 Объявляет — auto Found = std::find_if(std::begin(ConnectionChannelInfos), std::end(ConnectionChannelInfos), [=](const ChannelInfo* Info) {return Info->Channel == InChannel; });
446 Если (Found == std::end(ConnectionChannelInfos))
448   Возвращает false
450 Возвращает (*Found)->bConnected
```

<a id="sym-423972"></a>

## AJA::Private::DeviceConnection::CommandList::IsChannelConnect::__anonbb071be60402

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 445 · function

```
AJA::Private::DeviceConnection::CommandList::IsChannelConnect::__anonbb071be60402(const ChannelInfo* Info)
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — [=]
445 Возвращает Info->Channel == InChannel
```

<a id="sym-423973"></a>

## AJA::Private::DeviceConnection::CommandList::SetChannelConnected

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 453 · function

```
void AJA::Private::DeviceConnection::CommandList::SetChannelConnected(NTV2Channel InChannel,bool bConnected)
```

Границы Ctags · строки 453–465

```
455 Объявляет — AJAAutoLock Lock(&Connection.ChannelLock);
457 Объявляет — std::vector<ChannelInfo*>& ConnectionChannelInfos = Connection.ChannelInfos;
459 Объявляет — auto Found = std::find_if(std::begin(ConnectionChannelInfos), std::end(ConnectionChannelInfos), [=](const ChannelInfo* Info) {return Info->Channel == InChannel; });
460 Вызывает assert(Found != std::end(ConnectionChannelInfos))
461 Если (Found != std::end(ConnectionChannelInfos))
463   Записывает в (*Found)->bConnected значение bConnected
```

<a id="sym-423974"></a>

## AJA::Private::DeviceConnection::CommandList::SetChannelConnected::__anonbb071be60502

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 459 · function

```
AJA::Private::DeviceConnection::CommandList::SetChannelConnected::__anonbb071be60502(const ChannelInfo* Info)
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [=]
459 Возвращает Info->Channel == InChannel
```

<a id="sym-423975"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterAnalogLtc

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 467 · function

```
bool AJA::Private::DeviceConnection::CommandList::RegisterAnalogLtc(EAnalogLTCSource InSource,NTV2FrameRate InFrameRate,bool bUseReferencePin)
```

Границы Ctags · строки 467–562

```
469 Объявляет — AJAAutoLock Lock(&Connection.ChannelLock);
471 Если (!Connection.Lock_IsInitialize() && !Connection.Lock_Initialize())
473   Возвращает false
476 Если (!NTV2_IS_VALID_NTV2FrameRate(InFrameRate))
478   Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to read LTC from the reference input '%d' on device '%s' but it is not supported by the device.\n", uint32_t(InSource) + 1, Connection.Card->GetDisplayName().c_str())
479   Возвращает false
483 Объявляет — bool bResult = true;
484 Если (bResult && ::NTV2DeviceGetNumLTCInputs(Connection.Card->GetDeviceID()) <= (uint32_t)InSource)
486   Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to read LTC from the LTC input '%d' on device '%s' but it is not supported by the device.\n", uint32_t(InSource) + 1, Connection.Card->GetDisplayName().c_str())
487   Записывает в bResult значение false
491 Если (Connection.LTCFrameRate != NTV2_FRAMERATE_INVALID)
493   Вызывает UE_LOGF(LogAjaCore, Error, "Device: The device '%s' is already reading timecode from LTC input with frame rate '%s' and only one is supported.", Connection.Card->GetDisplayName().c_str(), NTV2FrameRateToString(Connection.LTCFrameRate).c_str())
494   Записывает в bResult значение false
498 Если (bResult && bUseReferencePin)
500   Если (!::NTV2DeviceCanDoLTCInOnRefPort(Connection.Card->GetDeviceID()))
502     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to read LTC from reference pin on device '%s' but it doesn't have that capability.\n", Connection.Card->GetDisplayName().c_str())
503     Записывает в bResult значение false
507   Если (bResult && Connection.bAnalogLtcFromReferenceInput)
509     Вызывает UE_LOGF(LogAjaCore, Error, "Device: The reference pin is already used to read LTC timecode on device '%s'.\n", Connection.Card->GetDisplayName().c_str())
510     Записывает в bResult значение false
514   Если (bResult && Connection.bOutputReferenceSet && Connection.OutputReferenceType == EAJAReferenceType::EAJA_REFERENCETYPE_EXTERNAL)
516     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to read LTC from the reference input on device '%s' but the reference is already used as a genlock source.\n", Connection.Card->GetDisplayName().c_str())
517     Записывает в bResult значение false
522 Если (bResult)
524   Объявляет — auto Found = std::find_if(std::begin(Connection.ChannelInfos), std::end(Connection.ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == NTV2_CHANNEL1; });
525   Если (Found != std::end(Connection.ChannelInfos))
528     Объявляет — const ChannelInfo* FoundChannel = *Found;
529     Объявляет — const NTV2FrameRate ChannelFrameRate = ::GetNTV2FrameRateFromVideoFormat(FoundChannel->VideoFormat);
530     Если (!::IsMultiFormatCompatible(InFrameRate, ChannelFrameRate))
532       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Trying to read LTC with FrameRate '%s' but it's not compatible with card's (channel 1) current FrameRate of '%s' on device '%s'.\n", NTV2FrameRateToString(InFrameRate).c_str(), NTV2FrameRateToString(ChannelFrameRate).c_str(), Connection.Card->GetDisplayName().c_str())
533       Записывает в bResult значение false
536   Иначе
539     Вызывает Connection.Card->SetFrameRate(InFrameRate)
544 Если (bResult)
546   Записывает в Connection.LTCFrameRate значение InFrameRate
549   Если (bUseReferencePin)
551     Вызывает AJA_CHECK(Connection.Card->SetLTCInputEnable(true))
552     Записывает в Connection.bAnalogLtcFromReferenceInput значение true
556 Если (!bResult && !Connection.Lock_IsInitialize())
558   Вызывает Connection.Lock_UnInitialize()
561 Возвращает bResult
```

<a id="sym-423976"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterAnalogLtc::__anonbb071be60602

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 524 · function

```
AJA::Private::DeviceConnection::CommandList::RegisterAnalogLtc::__anonbb071be60602(const ChannelInfo* Info)
```

Лямбда AST · строки 524–524

```
524 Захват лямбды — [=]
524 Возвращает Info->Channel == NTV2_CHANNEL1
```

<a id="sym-423977"></a>

## AJA::Private::DeviceConnection::CommandList::UnregisterAnalogLtc

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 564 · function

```
void AJA::Private::DeviceConnection::CommandList::UnregisterAnalogLtc(bool bUseReferencePin)
```

Границы Ctags · строки 564–584

```
566 Объявляет — AJAAutoLock Lock(&Connection.ChannelLock);
568 Вызывает assert(Connection.LTCFrameRate != NTV2_FRAMERATE_INVALID)
569 Вызывает assert(Connection.Lock_IsInitialize())
572 Если (bUseReferencePin)
574   Вызывает AJA_CHECK(Connection.Card->SetLTCInputEnable(false))
575   Записывает в Connection.bAnalogLtcFromReferenceInput значение false
578 Записывает в Connection.LTCFrameRate значение NTV2_FRAMERATE_INVALID
580 Если (!Connection.Lock_IsInitialize())
582   Вызывает Connection.Lock_UnInitialize()
```

<a id="sym-423978"></a>

## AJA::Private::DeviceConnection::CommandList::RegisterReference

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 586 · function

```
bool AJA::Private::DeviceConnection::CommandList::RegisterReference(EAJAReferenceType InOutputReferenceType,NTV2Channel InOutputReferenceChannel)
```

Границы Ctags · строки 586–643

```
588 Объявляет — AJAAutoLock Lock(&Connection.ChannelLock);
590 Если (Connection.bOutputReferenceSet)
592   Если (Connection.OutputReferenceType != InOutputReferenceType)
594     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Couldn't set the reference (%s) for output on device %s. The type was already setup with %s.\n", Helpers::ReferenceTypeToString(InOutputReferenceType), Connection.Card->GetDisplayName().c_str(), Helpers::ReferenceTypeToString(Connection.OutputReferenceType))
595     Возвращает false
598   Если (Connection.OutputReferenceType == EAJAReferenceType::EAJA_REFERENCETYPE_INPUT && Connection.OutputReferenceChannel != InOutputReferenceChannel)
600     Вызывает UE_LOGF(LogAjaCore, Error, "Device: Couldn't set the reference (%s) for output on device %s. The input was already setup with %d.\n", Helpers::ReferenceTypeToString(InOutputReferenceType), Connection.Card->GetDisplayName().c_str(), Connection.OutputReferenceChannel)
601     Возвращает false
604   Возвращает true
607 Выбор ветви — switch (InOutputReferenceType)
609   Ветка EAJAReferenceType::EAJA_REFERENCETYPE_EXTERNAL
611     Если (Connection.bAnalogLtcFromReferenceInput)
613       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Couldn't set the reference (%s) for output channel %d on device %s. The reference is used to read analog LTC.\n", Helpers::ReferenceTypeToString(InOutputReferenceType), InOutputReferenceChannel, Connection.Card->GetDisplayName().c_str())
614       Возвращает false
616     Вызывает AJA_CHECK(Connection.Card->SetLTCInputEnable(false))
617     Вызывает AJA_CHECK(Connection.Card->SetReference(NTV2_REFERENCE_EXTERNAL))
618     Выходит из ближайшего цикла или switch — break;
620   Ветка EAJAReferenceType::EAJA_REFERENCETYPE_INPUT
622     Объявляет — NTV2ReferenceSource Input = NTV2InputSourceToReferenceSource(NTV2ChannelToInputSource(InOutputReferenceChannel));
623     Если (Input == NTV2_NUM_REFERENCE_INPUTS)
625       Вызывает UE_LOGF(LogAjaCore, Error, "Device: Couldn't set the reference source on device '%s. The Channel index is invalid.", Connection.Card->GetDisplayName().c_str())
626       Возвращает false
628     Вызывает AJA_CHECK(Connection.Card->SetReference(Input))
629     Выходит из ближайшего цикла или switch — break;
631   Ветка EAJAReferenceType::EAJA_REFERENCETYPE_FREERUN
632   Ветка default
633     Вызывает AJA_CHECK(Connection.Card->SetReference(NTV2_REFERENCE_FREERUN))
636 Записывает в Connection.bOutputReferenceSet значение true
637 Записывает в Connection.OutputReferenceType значение InOutputReferenceType
638 Записывает в Connection.OutputReferenceChannel значение InOutputReferenceChannel
640 Вызывает ::Sleep(50 * 1)
642 Возвращает true
```

<a id="sym-423979"></a>

## AJA::Private::DeviceConnection::CommandList::UnregisterReference

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 645 · function

```
void AJA::Private::DeviceConnection::CommandList::UnregisterReference(NTV2Channel InChannel)
```

Границы Ctags · строки 645–662

```
647 Объявляет — AJAAutoLock Lock(&Connection.ChannelLock);
648 Объявляет — auto Found = std::find_if(std::begin(Connection.ChannelInfos), std::end(Connection.ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == InChannel; });
650 Если (Found == std::end(Connection.ChannelInfos))
652   Записывает в Connection.bOutputReferenceSet значение false
653   Завершает вызов без значения
656 Объявляет — const ChannelInfo* FoundChannel = *Found;
657 Объявляет — const bool bOutputChannelUsingRefPin = FoundChannel->RefCounter > 1 && Connection.OutputReferenceType == AJA::EAJAReferenceType::EAJA_REFERENCETYPE_EXTERNAL;
658 Если (!bOutputChannelUsingRefPin)
660   Записывает в Connection.bOutputReferenceSet значение false
```

<a id="sym-423980"></a>

## AJA::Private::DeviceConnection::CommandList::UnregisterReference::__anonbb071be60702

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 648 · function

```
AJA::Private::DeviceConnection::CommandList::UnregisterReference::__anonbb071be60702(const ChannelInfo* Info)
```

Лямбда AST · строки 648–648

```
648 Захват лямбды — [=]
648 Возвращает Info->Channel == InChannel
```

<a id="sym-423981"></a>

## AJA::Private::DeviceConnection::NewCNTV2Card

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 666 · function

```
CNTV2Card * AJA::Private::DeviceConnection::NewCNTV2Card(uint32_t InDeviceIndex)
```

AST · строки 666–686

```
668 Объявляет — CNTV2Card* Result = new CNTV2Card(InDeviceIndex);
670 Объявляет — uint32_t Counter = 0;
671 Цикл с условием — while (!Result->IsDeviceReady())
673   Объявляет — const DWORD SleepMilli = 10;
674   Объявляет — const DWORD TimeoutMilli = 2000;
675   Если (Counter * SleepMilli > TimeoutMilli)
677     Вызывает UE_LOGF(LogAjaCore, Warning, "Device: Can't get the device initialized.\n")
678     Операция — delete Result
679     Возвращает nullptr
681   Операция — ++Counter
682   Вызывает ::Sleep(SleepMilli)
685 Возвращает Result
```

<a id="sym-423982"></a>

## AJA::Private::DeviceConnection::DeviceConnection

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 688 · function

```
AJA::Private::DeviceConnection::DeviceConnection(const AJADeviceOptions & InDeviceOption)
```

AST · строки 688–704

```
689 Инициализирует — : DeviceOption(InDeviceOption) , Card(nullptr) , TaskMode(NTV2_TASK_MODE_INVALID) , bHasBiDirectionalSDI(false) , bAnalogLtcFromReferenceInput(false) , LTCFrameRate(NTV2FrameRate::NTV2_FRAMERATE_INVALID) , bOutputReferenceSet(false) , OutputReferenceType(EAJAReferenceType::EAJA_REFERENCETYPE_FREERUN) , OutputReferenceChannel(NTV2_CHANNEL_INVALID) , NotMultiVideoFormat(NTV2_FORMAT_UNKNOWN) , bStopRequested(false)
701 Вызывает CommandThread.Attach(&DeviceConnection::StaticThread, this)
702 Вызывает CommandThread.SetPriority(AJA_ThreadPriority_Normal)
703 Вызывает CommandThread.Start()
```

<a id="sym-423983"></a>

## AJA::Private::DeviceConnection::~DeviceConnection

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 706 · function

```
AJA::Private::DeviceConnection::~DeviceConnection()
```

AST · строки 706–713

```
708 Вызывает assert(Card == nullptr)
709 Вызывает assert(ChannelInfos.size() == 0)
710 Вызывает assert(Commands.Size() == 0)
712 Вызывает CommandThread.Kill(-1)
```

<a id="sym-423984"></a>

## AJA::Private::DeviceConnection::SetOnInterruptEvent

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 715 · function

```
FDelegateHandle AJA::Private::DeviceConnection::SetOnInterruptEvent(NTV2Channel InChannel,AJA::Private::DeviceConnection::FOnVerticalInterrupt::FDelegate OnInterrupt)
```

AST · строки 715–737

```
717 Объявляет — FDelegateHandle DelegateHandle;
719 Объявляет — AJAAutoLock Lock(&ChannelInfoLock);
720 Объявляет — auto FoundIt = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == InChannel; });
722 Если (FoundIt != std::end(ChannelInfos))
724   Объявляет — ChannelInfo* FoundChannel = *FoundIt;
726   Если (FoundChannel->SyncThread)
728     Записывает в DelegateHandle значение FoundChannel->SyncThread->OnVerticalInterrupt().Add(MoveTemp(OnInterrupt))
730   Иначе
732     Вызывает UE_LOGF(LogAjaCore, Error, "No sync thread available when calling SetOnInterruptEvent.")
736 Возвращает DelegateHandle
```

<a id="sym-423985"></a>

## AJA::Private::DeviceConnection::SetOnInterruptEvent::__anonbb071be60802

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 720 · function

```
AJA::Private::DeviceConnection::SetOnInterruptEvent::__anonbb071be60802(const ChannelInfo* Info)
```

Лямбда AST · строки 720–720

```
720 Захват лямбды — [=]
720 Возвращает Info->Channel == InChannel
```

<a id="sym-423986"></a>

## AJA::Private::DeviceConnection::ClearOnInterruptEvent

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 739 · function

```
void AJA::Private::DeviceConnection::ClearOnInterruptEvent(NTV2Channel InChannel,FDelegateHandle DelegateHandle)
```

AST · строки 739–754

```
741 Объявляет — AJAAutoLock Lock(&ChannelInfoLock);
742 Объявляет — auto FoundIt = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == InChannel; });
743 Если (FoundIt == std::end(ChannelInfos))
745   Завершает вызов без значения
748 Объявляет — ChannelInfo* FoundChannel = *FoundIt;
750 Если (FoundChannel->SyncThread)
752   Вызывает FoundChannel->SyncThread->OnVerticalInterrupt().Remove(DelegateHandle)
```

<a id="sym-423987"></a>

## AJA::Private::DeviceConnection::ClearOnInterruptEvent::__anonbb071be60902

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 742 · function

```
AJA::Private::DeviceConnection::ClearOnInterruptEvent::__anonbb071be60902(const ChannelInfo* Info)
```

Лямбда AST · строки 742–742

```
742 Захват лямбды — [=]
742 Возвращает Info->Channel == InChannel
```

<a id="sym-423988"></a>

## AJA::Private::DeviceConnection::WaitForInputOrOutputInterrupt

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 756 · function

```
bool AJA::Private::DeviceConnection::WaitForInputOrOutputInterrupt(NTV2Channel InChannel,int32_t InRepeatCount,EInterruptType InInterrupt)
```

AST · строки 756–827

```
764 Объявляет — bool bResult = false;
766 Объявляет — ChannelInfo* FoundChannel = nullptr;
768 Объявляет — AJAAutoLock Lock(&ChannelInfoLock);
769 Объявляет — auto Found = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == InChannel; });
770 Если (Found == std::end(ChannelInfos))
772   Возвращает false
774 Записывает в FoundChannel значение *Found
782 Объявляет — const bool bIsFormatB = ::IsVideoFormatB(FoundChannel->VideoFormat);
784 Объявляет — EInterruptType InterruptType = EInterruptType::InputField;
785 Если (InInterrupt != EInterruptType::Auto)
787   Записывает в InterruptType значение InInterrupt
789 Иначе
789   Если (bIsFormatB)
791     Записывает в InterruptType значение EInterruptType::VerticalInterrupt
794 Цикл с условием — while (InRepeatCount > 0)
796   Операция — --InRepeatCount
797   Вызывает assert(FoundChannel)
798   Если (FoundChannel->SyncThread)
800     Записывает в bResult значение FoundChannel->SyncThread->Wait_ExternalThread()
802   Иначе
804     Записывает в bResult значение false
805     Вызывает ensureAlwaysMsgf(false, TEXT("Expected a sync thread but there was none."))
808   Объявляет — bool bDoAnotherWaitForField = false;
810   Если (bResult && InterruptType == EInterruptType::InputField)
812     Записывает в bDoAnotherWaitForField значение !SyncThreadInfoThread::IsCurrentField(this, FoundChannel, NTV2_FIELD0)
815   Если (bDoAnotherWaitForField)
817     Операция — ++InRepeatCount
820   Если (bResult && !bDoAnotherWaitForField)
822     Выходит из ближайшего цикла или switch — break;
826 Возвращает bResult
```

<a id="sym-423989"></a>

## AJA::Private::DeviceConnection::WaitForInputOrOutputInterrupt::__anonbb071be60a02

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 769 · function

```
AJA::Private::DeviceConnection::WaitForInputOrOutputInterrupt::__anonbb071be60a02(const ChannelInfo* Info)
```

Лямбда AST · строки 769–769

```
769 Захват лямбды — [=]
769 Возвращает Info->Channel == InChannel
```

<a id="sym-423990"></a>

## AJA::Private::DeviceConnection::WaitForInputOrOutputInputField

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 829 · function

```
bool AJA::Private::DeviceConnection::WaitForInputOrOutputInputField(NTV2Channel InChannel,int32_t InRepeatCount,NTV2FieldID & OutInputField)
```

AST · строки 829–870

```
833 Объявляет — bool bResult = false;
834 Записывает в OutInputField значение NTV2_FIELD_INVALID
836 Объявляет — ChannelInfo* FoundChannel = nullptr;
838 Объявляет — AJAAutoLock Lock(&ChannelInfoLock);
839 Объявляет — auto Found = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == InChannel; });
840 Если (Found == std::end(ChannelInfos))
842   Возвращает false
844 Записывает в FoundChannel значение *Found
847 Цикл с условием — while (InRepeatCount > 0)
849   Операция — --InRepeatCount
850   Вызывает assert(FoundChannel)
851   Если (FoundChannel->SyncThread)
853     Записывает в bResult значение FoundChannel->SyncThread->Wait_ExternalThread()
855   Иначе
857     Записывает в bResult значение false
858     Вызывает ensureAlwaysMsgf(false, TEXT("Expected a sync thread but there was none."))
861   Если (bResult)
863     Записывает в OutInputField значение SyncThreadInfoThread::IsCurrentField(this, FoundChannel, NTV2_FIELD0) ? NTV2_FIELD0 : NTV2_FIELD1
864     Выходит из ближайшего цикла или switch — break;
869 Возвращает bResult
```

<a id="sym-423991"></a>

## AJA::Private::DeviceConnection::WaitForInputOrOutputInputField::__anonbb071be60b02

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 839 · function

```
AJA::Private::DeviceConnection::WaitForInputOrOutputInputField::__anonbb071be60b02(const ChannelInfo* Info)
```

Лямбда AST · строки 839–839

```
839 Захват лямбды — [=]
839 Возвращает Info->Channel == InChannel
```

<a id="sym-423992"></a>

## AJA::Private::DeviceConnection::GetVideoFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 872 · function

```
NTV2VideoFormat AJA::Private::DeviceConnection::GetVideoFormat(NTV2Channel InChannel)
```

AST · строки 872–882

```
874 Объявляет — AJAAutoLock Lock(&ChannelInfoLock);
876 Объявляет — auto Found = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Info) {return Info->Channel == InChannel; });
877 Если (Found == std::end(ChannelInfos))
879   Возвращает (*Found)->VideoFormat
881 Возвращает NTV2VideoFormat::NTV2_FORMAT_UNKNOWN
```

<a id="sym-423993"></a>

## AJA::Private::DeviceConnection::GetVideoFormat::__anonbb071be60c02

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 876 · function

```
AJA::Private::DeviceConnection::GetVideoFormat::__anonbb071be60c02(const ChannelInfo* Info)
```

Лямбда AST · строки 876–876

```
876 Захват лямбды — [=]
876 Возвращает Info->Channel == InChannel
```

<a id="sym-423994"></a>

## AJA::Private::DeviceConnection::GetBaseFrameBufferIndex

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 884 · function

```
uint32_t AJA::Private::DeviceConnection::GetBaseFrameBufferIndex(NTV2Channel InChannel)
```

AST · строки 884–894

```
886 Объявляет — AJAAutoLock Lock(&ChannelInfoLock);
888 Объявляет — auto Found = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Info) {return Info->Channel == InChannel; });
889 Если (Found != std::end(ChannelInfos))
891   Возвращает (*Found)->BaseFrameBufferIndex
893 Возвращает 0
```

<a id="sym-423995"></a>

## AJA::Private::DeviceConnection::GetBaseFrameBufferIndex::__anonbb071be60d02

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 888 · function

```
AJA::Private::DeviceConnection::GetBaseFrameBufferIndex::__anonbb071be60d02(const ChannelInfo* Info)
```

Лямбда AST · строки 888–888

```
888 Захват лямбды — [=]
888 Возвращает Info->Channel == InChannel
```

<a id="sym-423996"></a>

## AJA::Private::DeviceConnection::WaitForInputFrameReceived

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 896 · function

```
bool AJA::Private::DeviceConnection::WaitForInputFrameReceived(NTV2Channel InChannel)
```

AST · строки 896–929

```
898 Объявляет — ChannelInfo* FoundChannelInfo = nullptr;
899 Объявляет — NTV2VideoFormat VideoFormat = NTV2VideoFormat::NTV2_FORMAT_UNKNOWN;
901 Объявляет — AJAAutoLock Lock(&ChannelInfoLock);
902 Объявляет — auto Found = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == InChannel; });
903 Если (Found != std::end(ChannelInfos))
905   Записывает в VideoFormat значение (*Found)->VideoFormat
906   Если ((*Found)->bIsOwned)
908     Записывает в FoundChannelInfo значение *Found
909     Если (!FoundChannelInfo->WaitForInput)
911       Записывает в FoundChannelInfo->WaitForInput значение std::make_unique<WaitForInputInfo>()
917 Объявляет — bool bResult = false;
918 Если (FoundChannelInfo)
920   Записывает в bResult значение FoundChannelInfo->WaitForInput->WaitForInput()
922 Иначе
925   Объявляет — const DeviceConnection::EInterruptType InterruptType = ::IsPSF(VideoFormat) ? DeviceConnection::EInterruptType::InputField : DeviceConnection::EInterruptType::VerticalInterrupt;
926   Записывает в bResult значение WaitForInputOrOutputInterrupt(InChannel, 1, InterruptType)
928 Возвращает bResult
```

<a id="sym-423997"></a>

## AJA::Private::DeviceConnection::WaitForInputFrameReceived::__anonbb071be60e02

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 902 · function

```
AJA::Private::DeviceConnection::WaitForInputFrameReceived::__anonbb071be60e02(const ChannelInfo* Info)
```

Лямбда AST · строки 902–902

```
902 Захват лямбды — [=]
902 Возвращает Info->Channel == InChannel
```

<a id="sym-423998"></a>

## AJA::Private::DeviceConnection::OnInputFrameReceived

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 931 · function

```
void AJA::Private::DeviceConnection::OnInputFrameReceived(NTV2Channel InChannel)
```

AST · строки 931–948

```
933 Объявляет — ChannelInfo* FoundChannelInfo = nullptr;
935 Объявляет — AJAAutoLock Lock(&ChannelInfoLock);
937 Объявляет — auto Found = std::find_if(std::begin(ChannelInfos), std::end(ChannelInfos), [=](const ChannelInfo* Info) { return Info->Channel == InChannel; });
938 Если (Found != std::end(ChannelInfos))
940   Записывает в FoundChannelInfo значение *Found
944 Если (FoundChannelInfo && FoundChannelInfo->WaitForInput)
946   Вызывает FoundChannelInfo->WaitForInput->NotifyAll()
```

<a id="sym-423999"></a>

## AJA::Private::DeviceConnection::OnInputFrameReceived::__anonbb071be60f02

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 937 · function

```
AJA::Private::DeviceConnection::OnInputFrameReceived::__anonbb071be60f02(const ChannelInfo* Info)
```

Лямбда AST · строки 937–937

```
937 Захват лямбды — [=]
937 Возвращает Info->Channel == InChannel
```

<a id="sym-424000"></a>

## AJA::Private::DeviceConnection::ClearFormat

Plugins/Media/AjaMedia/Source/Aja/Private/Device.cpp, строка 950 · function

```
void AJA::Private::DeviceConnection::ClearFormat()
```

Выполняет присваивание NotMultiVideoFormat из NTV2_FORMAT_UNKNOWN. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 950–953

```
952 Записывает в NotMultiVideoFormat значение NTV2_FORMAT_UNKNOWN
```

