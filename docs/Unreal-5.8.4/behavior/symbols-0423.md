# Записи 422001–423000

[По модулям](README.md) · [Предыдущий том](symbols-0422.md) · [Следующий том](symbols-0424.md)

<a id="sym-422001"></a>

## draco::GltfDecoder::AddAttributesToDracoMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 143 · prototype

```
Status draco::GltfDecoder::AddAttributesToDracoMesh(BuilderT * builder)
```

Комментарий исходника

```
Adds all of the attributes from the glTF file to a Draco mesh.
GatherAttributeAndMaterialStats() must be called before this function. The
GeometryAttribute::MATERIAL attribute will be created only if the glTF file
contains more than one material.
```

<a id="sym-422002"></a>

## draco::GltfDecoder::AddAttributeValuesToBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 148 · prototype

```
Status draco::GltfDecoder::AddAttributeValuesToBuilder(const std::string & attribute_name,const tinygltf::Accessor & accessor,const std::vector<uint32_t> & indices_data,int att_id,int number_of_elements,const Eigen::Matrix4d & transform_matrix,BuilderT * builder)
```

Комментарий исходника

```
Copies attribute data from |accessor| and adds it to a Draco mesh using the
geometry builder |builder|.
```

<a id="sym-422003"></a>

## draco::GltfDecoder::AddTangentToBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 163 · prototype

```
Status draco::GltfDecoder::AddTangentToBuilder(const tinygltf::Accessor & accessor,const std::vector<uint32_t> & indices_data,int att_id,int number_of_elements,const Eigen::Matrix4d & transform_matrix,bool reverse_winding,BuilderT * builder)
```

Комментарий исходника

```
Copies the tangent attribute data from |accessor| and adds it to a Draco
mesh. This function will transform all of the data by |transform_matrix|
and then normalize before adding the data to the Draco mesh.
|indices_data| is the indices data from the glTF file. |att_id| is the
attribute id of the tangent attribute in the Draco mesh.
|number_of_elements| is the number of faces or points this function will
process. |reverse_winding| if set will change the orientation of the data.
```

<a id="sym-422004"></a>

## draco::GltfDecoder::AddTexCoordToBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 177 · prototype

```
Status draco::GltfDecoder::AddTexCoordToBuilder(const tinygltf::Accessor & accessor,const std::vector<uint32_t> & indices_data,int att_id,int number_of_elements,bool reverse_winding,BuilderT * builder)
```

Комментарий исходника

```
Copies the texture coordinate attribute data from |accessor| and adds it to
a Draco mesh. This function will flip the data on the horizontal axis as
Draco meshes store the texture coordinates differently than glTF.
|indices_data| is the indices data from the glTF file. |att_id| is the
attribute id of the texture coordinate attribute in the Draco mesh.
|number_of_elements| is the number of faces or points this function will
process. |reverse_winding| if set will change the orientation of the data.
```

<a id="sym-422005"></a>

## draco::GltfDecoder::AddFeatureIdToBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 188 · prototype

```
Status draco::GltfDecoder::AddFeatureIdToBuilder(const tinygltf::Accessor & accessor,const std::vector<uint32_t> & indices_data,int att_id,int number_of_elements,bool reverse_winding,const std::string & attribute_name,BuilderT * builder)
```

Комментарий исходника

```
Copies the mesh feature ID attribute data from |accessor| and adds it to a
Draco mesh. |indices_data| is the indices data from the glTF file. |att_id|
is the attribute ID of the mesh feature ID attribute in the Draco mesh.
|number_of_elements| is the number of faces or points this function will
process. |reverse_winding| if set will change the orientation of the data.
```

<a id="sym-422006"></a>

## draco::GltfDecoder::AddTransformedDataToBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 204 · prototype

```
Status draco::GltfDecoder::AddTransformedDataToBuilder(const tinygltf::Accessor & accessor,const std::vector<uint32_t> & indices_data,int att_id,int number_of_elements,const Eigen::Matrix4d & transform_matrix,bool normalize,bool reverse_winding,BuilderT * builder)
```

Комментарий исходника

```
Copies the attribute data from |accessor| and adds it to a Draco mesh.
This function will transform all of the data by |transform_matrix| before
adding the data to the Draco mesh. |indices_data| is the indices data
from the glTF file. |att_id| is the attribute id of the attribute in the
Draco mesh. |number_of_elements| is the number of faces or points this
function will process. |normalize| if set will normalize all of the vector
data after transformation. |reverse_winding| if set will change the
orientation of the data.
```

<a id="sym-422007"></a>

## draco::GltfDecoder::SetValuesForBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 213 · prototype

```
void draco::GltfDecoder::SetValuesForBuilder(const std::vector<uint32_t> & indices_data,int att_id,int number_of_elements,const std::vector<T> & data,bool reverse_winding,TriangleSoupMeshBuilder * builder)
```

Комментарий исходника

```
Sets values in |data| into the builder |builder| for |att_id|.
```

<a id="sym-422008"></a>

## draco::GltfDecoder::SetValuesForBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 218 · prototype

```
void draco::GltfDecoder::SetValuesForBuilder(const std::vector<uint32_t> & indices_data,int att_id,int number_of_elements,const std::vector<T> & data,bool reverse_winding,PointCloudBuilder * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-422009"></a>

## draco::GltfDecoder::SetValuesPerFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 226 · prototype

```
void draco::GltfDecoder::SetValuesPerFace(const std::vector<uint32_t> & indices_data,int att_id,int number_of_faces,const std::vector<T> & data,bool reverse_winding,TriangleSoupMeshBuilder * mb)
```

Комментарий исходника

```
Sets values in |data| into the mesh builder |mb| for |att_id|.
|reverse_winding| if set will change the orientation of the data.
```

<a id="sym-422010"></a>

## draco::GltfDecoder::GetDataContentAddress

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 234 · prototype

```
const void * draco::GltfDecoder::GetDataContentAddress(const T & data) const
```

Комментарий исходника

```
Returns an address pointing to the content stored in |data|. This is used
when passing values to mesh / point cloud builder when the input type can
be either a VectorD or an arithmetic type.
```

<a id="sym-422011"></a>

## draco::GltfDecoder::AddAttributeDataByTypes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 240 · prototype

```
Status draco::GltfDecoder::AddAttributeDataByTypes(const tinygltf::Accessor & accessor,const std::vector<uint32_t> & indices_data,int att_id,int number_of_elements,bool reverse_winding,BuilderT * builder)
```

Комментарий исходника

```
Adds the attribute data in |accessor| to |mb| for unique attribute
|att_id|. |indices_data| is the mesh's indices data. |reverse_winding| if
set will change the orientation of the data.
```

<a id="sym-422012"></a>

## draco::GltfDecoder::CopyTextures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 247 · prototype

```
Status draco::GltfDecoder::CopyTextures(T * owner)
```

Комментарий исходника

```
Adds the textures to |owner|.
```

<a id="sym-422013"></a>

## draco::GltfDecoder::SetAttributePropertiesOnDracoMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 250 · prototype

```
void draco::GltfDecoder::SetAttributePropertiesOnDracoMesh(Mesh * mesh)
```

Комментарий исходника

```
Sets extra attribute properties on a constructed draco mesh.
```

<a id="sym-422014"></a>

## draco::GltfDecoder::AddMaterialsToDracoMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 253 · prototype

```
Status draco::GltfDecoder::AddMaterialsToDracoMesh(Mesh * mesh)
```

Комментарий исходника

```
Adds the materials to |mesh|.
```

<a id="sym-422015"></a>

## draco::GltfDecoder::AddMaterialDataToBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 258 · prototype

```
Status draco::GltfDecoder::AddMaterialDataToBuilder(int material_value,int number_of_elements,BuilderT * builder)
```

Комментарий исходника

```
Adds the material data for the GeometryAttribute::MATERIAL attribute to the
Draco mesh.
```

<a id="sym-422016"></a>

## draco::GltfDecoder::AddMaterialDataToBuilderInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 261 · prototype

```
Status draco::GltfDecoder::AddMaterialDataToBuilderInternal(T material_value,int number_of_faces,TriangleSoupMeshBuilder * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-422017"></a>

## draco::GltfDecoder::AddMaterialDataToBuilderInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 264 · prototype

```
Status draco::GltfDecoder::AddMaterialDataToBuilderInternal(T material_value,int number_of_points,PointCloudBuilder * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-422018"></a>

## draco::GltfDecoder::CheckAndAddTextureToDracoMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 274 · prototype

```
Status draco::GltfDecoder::CheckAndAddTextureToDracoMaterial(int texture_index,int tex_coord_attribute_index,const tinygltf::ExtensionMap & tex_info_ext,Material * material,TextureMap::Type type)
```

Комментарий исходника

```
Checks if the glTF file contains a texture. If there is a texture, this
function will read the texture data and add it to the Draco |material|. If
there is no texture, this function will return OkStatus(). |texture_info|
is the data structure containing information about the texture in the glTF
file. |type| is the type of texture defined by Draco. This is not the same
as the texture coordinate attribute id.
```

<a id="sym-422019"></a>

## draco::GltfDecoder::DecodeGltfToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 280 · prototype

```
Status draco::GltfDecoder::DecodeGltfToScene()
```

Комментарий исходника

```
Decode glTF file to scene.
```

<a id="sym-422020"></a>

## draco::GltfDecoder::AddLightsToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 283 · prototype

```
Status draco::GltfDecoder::AddLightsToScene()
```

Комментарий исходника

```
Decode glTF lights into a scene.
```

<a id="sym-422021"></a>

## draco::GltfDecoder::AddMaterialsVariantsNamesToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 286 · prototype

```
Status draco::GltfDecoder::AddMaterialsVariantsNamesToScene()
```

Комментарий исходника

```
Decodes glTF materials variants names into a scene.
```

<a id="sym-422022"></a>

## draco::GltfDecoder::AddAnimationsToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 290 · prototype

```
Status draco::GltfDecoder::AddAnimationsToScene()
```

Комментарий исходника

```
Decode glTF animations into a scene. All of the glTF nodes must be decoded
to the scene before this function is called.
```

<a id="sym-422023"></a>

## draco::GltfDecoder::DecodeNodeForScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 296 · prototype

```
Status draco::GltfDecoder::DecodeNodeForScene(int node_index,SceneNodeIndex parent_index)
```

Комментарий исходника

```
Decode glTF node into a Draco scene. |parent_index| is the index of the
parent node. If |node| is a root node set |parent_index| to
|kInvalidSceneNodeIndex|. All glTF lights must be decoded to the scene
before this function is called.
```

<a id="sym-422024"></a>

## draco::GltfDecoder::DecodePrimitiveForScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 299 · prototype

```
Status draco::GltfDecoder::DecodePrimitiveForScene(const tinygltf::Primitive & primitive,MeshGroup * mesh_group)
```

Комментарий исходника

```
Decode glTF primitive into a Draco scene.
```

<a id="sym-422025"></a>

## draco::GltfDecoder::DecodeMaterialsVariantsMappings

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 305 · prototype

```
Status draco::GltfDecoder::DecodeMaterialsVariantsMappings(const tinygltf::Value::Object & extension,std::vector<MeshGroup::MaterialsVariantsMapping> * mappings)
```

Комментарий исходника

```
Decodes glTF materials variants from |extension| and adds it into materials
variants |mappings|. Before calling this function, all materials variants
names must be decoded by calling AddMaterialsVariantsNamesToScene().
```

<a id="sym-422026"></a>

## draco::GltfDecoder::AddMeshFeaturesToDracoMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 311 · prototype

```
Status draco::GltfDecoder::AddMeshFeaturesToDracoMesh(Mesh * mesh)
```

Комментарий исходника

```
Decodes glTF mesh feature ID sets from all glTF primitives and adds them to
|mesh|.
```

<a id="sym-422027"></a>

## draco::GltfDecoder::AddMeshFeaturesToDracoMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 315 · prototype

```
Status draco::GltfDecoder::AddMeshFeaturesToDracoMesh(int node_index,Mesh * mesh)
```

Комментарий исходника

```
Decodes glTF mesh feature ID sets from glTF primitive in glTF node at
|node_index| and adds them to |mesh|.
```

<a id="sym-422028"></a>

## draco::GltfDecoder::AddStructuralMetadataToGeometry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 319 · prototype

```
Status draco::GltfDecoder::AddStructuralMetadataToGeometry(GeometryT * geometry)
```

Комментарий исходника

```
Decodes glTF structural metadata from glTF model and adds it to |geometry|.
```

<a id="sym-422029"></a>

## draco::GltfDecoder::DecodeMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 322 · prototype

```
Status draco::GltfDecoder::DecodeMeshFeatures(const tinygltf::Primitive & primitive,TextureLibrary * texture_library,Mesh * mesh)
```

Комментарий исходника

```
Decodes glTF mesh feature ID sets from |primitive| and adds them to |mesh|.
```

<a id="sym-422030"></a>

## draco::GltfDecoder::DecodeMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 327 · prototype

```
Status draco::GltfDecoder::DecodeMeshFeatures(const tinygltf::Value::Object & extension,TextureLibrary * texture_library,std::vector<std::unique_ptr<MeshFeatures>> * mesh_features)
```

Комментарий исходника

```
Decodes glTF mesh feature ID sets from |extension| and adds them to the
|mesh_features| vector.
```

<a id="sym-422031"></a>

## draco::GltfDecoder::AddAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 334 · prototype

```
StatusOr<int> draco::GltfDecoder::AddAttribute(const std::string & attribute_name,int component_type,int type,BuilderT * builder)
```

Комментарий исходника

```
Adds an attribute of type |attribute_name| to |builder|. Returns the
attribute id.
```

<a id="sym-422032"></a>

## draco::GltfDecoder::AddAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 340 · prototype

```
StatusOr<int> draco::GltfDecoder::AddAttribute(GeometryAttribute::Type attribute_type,int component_type,int type,BuilderT * builder)
```

Комментарий исходника

```
Adds an attribute of |attribute_type| to |builder|. Returns the attribute
id.
```

<a id="sym-422033"></a>

## draco::GltfDecoder::CheckKhrTextureTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 346 · prototype

```
StatusOr<bool> draco::GltfDecoder::CheckKhrTextureTransform(const tinygltf::ExtensionMap & extension,TextureTransform * transform)
```

Комментарий исходника

```
Returns true if the KHR_texture_transform extension is set in |extension|.
If the KHR_texture_transform extension is set then the values are returned
in |transform|.
```

<a id="sym-422034"></a>

## draco::GltfDecoder::AddGltfMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 350 · prototype

```
Status draco::GltfDecoder::AddGltfMaterial(int input_material_index,Material * output_material)
```

Комментарий исходника

```
Adds glTF material |input_material_index| to |output_material|.
```

<a id="sym-422035"></a>

## draco::GltfDecoder::DecodeMaterialUnlitExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 353 · prototype

```
void draco::GltfDecoder::DecodeMaterialUnlitExtension(const tinygltf::Material & input_material,Material * output_material)
```

Комментарий исходника

```
Adds unlit property from glTF |input_material| to |output_material|.
```

<a id="sym-422036"></a>

## draco::GltfDecoder::DecodeMaterialSheenExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 357 · prototype

```
Status draco::GltfDecoder::DecodeMaterialSheenExtension(const tinygltf::Material & input_material,Material * output_material)
```

Комментарий исходника

```
Adds sheen properties from glTF |input_material| to |output_material|.
```

<a id="sym-422037"></a>

## draco::GltfDecoder::DecodeMaterialTransmissionExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 361 · prototype

```
Status draco::GltfDecoder::DecodeMaterialTransmissionExtension(const tinygltf::Material & input_material,Material * output_material)
```

Комментарий исходника

```
Adds transmission from glTF |input_material| to |output_material|.
```

<a id="sym-422038"></a>

## draco::GltfDecoder::DecodeMaterialClearcoatExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 365 · prototype

```
Status draco::GltfDecoder::DecodeMaterialClearcoatExtension(const tinygltf::Material & input_material,Material * output_material)
```

Комментарий исходника

```
Adds clearcoat properties from glTF |input_material| to |output_material|.
```

<a id="sym-422039"></a>

## draco::GltfDecoder::DecodeMaterialVolumeExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 369 · prototype

```
Status draco::GltfDecoder::DecodeMaterialVolumeExtension(const tinygltf::Material & input_material,int input_material_index,Material * output_material)
```

Комментарий исходника

```
Adds volume properties from glTF |input_material| to |output_material|.
```

<a id="sym-422040"></a>

## draco::GltfDecoder::DecodeMaterialIorExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 374 · prototype

```
Status draco::GltfDecoder::DecodeMaterialIorExtension(const tinygltf::Material & input_material,Material * output_material)
```

Комментарий исходника

```
Adds ior properties from glTF |input_material| to |output_material|.
```

<a id="sym-422041"></a>

## draco::GltfDecoder::DecodeMaterialSpecularExtension

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 378 · prototype

```
Status draco::GltfDecoder::DecodeMaterialSpecularExtension(const tinygltf::Material & input_material,Material * output_material)
```

Комментарий исходника

```
Adds specular properties from glTF |input_material| to |output_material|.
```

<a id="sym-422042"></a>

## draco::GltfDecoder::DecodeFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 383 · prototype

```
StatusOr<bool> draco::GltfDecoder::DecodeFloat(const std::string & name,const tinygltf::Value::Object & object,float * value)
```

Комментарий исходника

```
Decodes a float value with |name| from |object| to |value| and returns true
if a well-formed value with such |name| is present.
```

<a id="sym-422043"></a>

## draco::GltfDecoder::DecodeInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 389 · prototype

```
StatusOr<bool> draco::GltfDecoder::DecodeInt(const std::string & name,const tinygltf::Value::Object & object,int * value)
```

Комментарий исходника

```
Decodes an integer value with |name| from |object| to |value| and returns
true if a well-formed value with such |name| is present.
```

<a id="sym-422044"></a>

## draco::GltfDecoder::DecodeString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 395 · prototype

```
StatusOr<bool> draco::GltfDecoder::DecodeString(const std::string & name,const tinygltf::Value::Object & object,std::string * value)
```

Комментарий исходника

```
Decodes a string value with |name| from |object| to |value| and returns
true if a well-formed value with such |name| is present.
```

<a id="sym-422045"></a>

## draco::GltfDecoder::DecodePropertyTableData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 401 · prototype

```
StatusOr<bool> draco::GltfDecoder::DecodePropertyTableData(const std::string & name,const tinygltf::Value::Object & object,PropertyTable::Property::Data * data)
```

Комментарий исходника

```
Decodes data and data target from buffer view index with |name| in |object|
to |data| and returns true if a well-formed data is present.
```

<a id="sym-422046"></a>

## draco::GltfDecoder::DecodeVector3f

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 407 · prototype

```
StatusOr<bool> draco::GltfDecoder::DecodeVector3f(const std::string & name,const tinygltf::Value::Object & object,Vector3f * value)
```

Комментарий исходника

```
Decodes a 3D vector with |name| from |object| to |value| and returns true
if a well-formed vector with such |name| is present.
```

<a id="sym-422047"></a>

## draco::GltfDecoder::DecodeTexture

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 413 · prototype

```
Status draco::GltfDecoder::DecodeTexture(const std::string & name,TextureMap::Type type,const tinygltf::Value::Object & object,Material * material)
```

Комментарий исходника

```
Decodes a texture with |name| from |object| and adds it to |material| as a
texture map of |type|.
```

<a id="sym-422048"></a>

## draco::GltfDecoder::ParseTextureInfo

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 419 · prototype

```
Status draco::GltfDecoder::ParseTextureInfo(const std::string & texture_name,const tinygltf::Value::Object & container_object,tinygltf::TextureInfo * texture_info)
```

Комментарий исходника

```
Reads texture with |texture_name| from |container_object| into
|texture_info|.
```

<a id="sym-422049"></a>

## draco::GltfDecoder::AddMaterialsToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 425 · prototype

```
Status draco::GltfDecoder::AddMaterialsToScene()
```

Комментарий исходника

```
Adds the materials to the scene.
```

<a id="sym-422050"></a>

## draco::GltfDecoder::AddSkinsToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 428 · prototype

```
Status draco::GltfDecoder::AddSkinsToScene()
```

Комментарий исходника

```
Adds the skins to the scene.
```

<a id="sym-422051"></a>

## draco::GltfDecoder::MoveNonMaterialTextures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 434 · prototype

```
void draco::GltfDecoder::MoveNonMaterialTextures(Mesh * mesh)
```

Комментарий исходника

```
All material and non-material textures (e.g., from EXT_mesh_features) are
initially loaded into a texture library inside the the material library.
These methods move |non_material_textures| from material texture library
|material_tl| to non-material texture library |non_material_tl|.
```

<a id="sym-422052"></a>

## draco::GltfDecoder::MoveNonMaterialTextures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 435 · prototype

```
void draco::GltfDecoder::MoveNonMaterialTextures(Scene * scene)
```

Реализация для этой записи пока не установлена.

<a id="sym-422053"></a>

## draco::GltfDecoder::MoveNonMaterialTextures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 436 · prototype

```
void draco::GltfDecoder::MoveNonMaterialTextures(const std::unordered_set<Texture * > & non_material_textures,TextureLibrary * material_tl,TextureLibrary * non_material_tl)
```

Реализация для этой записи пока не установлена.

<a id="sym-422054"></a>

## draco::GltfDecoder::BuildMeshFromBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 443 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::GltfDecoder::BuildMeshFromBuilder(bool use_mesh_builder,TriangleSoupMeshBuilder * mb,PointCloudBuilder * pb)
```

Комментарий исходника

```
Builds and returns a mesh constructed from either mesh builder |mb| or
point cloud builder |pb|. Mesh builder is used if |use_mesh_builder| is set
to true.
```

<a id="sym-422055"></a>

## draco::GltfDecoder::PrimitiveSignature::PrimitiveSignature

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 510 · function

```
draco::GltfDecoder::PrimitiveSignature::PrimitiveSignature(const tinygltf::Primitive & primitive)
```

AST · строки 510–511

```
511 Инициализирует — : primitive(primitive)
511 Пустое тело функции.
```

<a id="sym-422056"></a>

## draco::GltfDecoder::PrimitiveSignature::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 512 · prototype

```
bool draco::GltfDecoder::PrimitiveSignature::operator ==(const PrimitiveSignature & signature) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422057"></a>

## draco::GltfDecoder::PrimitiveSignature::Hash::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_decoder.h, строка 514 · prototype

```
size_t draco::GltfDecoder::PrimitiveSignature::Hash::operator ()(const PrimitiveSignature & signature) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422058"></a>

## draco::GltfEncoder::GltfEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 46 · prototype

```
draco::GltfEncoder::GltfEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-422059"></a>

## draco::GltfEncoder::EncodeToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 51 · prototype

```
bool draco::GltfEncoder::EncodeToFile(const T & geometry,const std::string & file_name,const std::string & base_dir)
```

Комментарий исходника

```
Encodes the geometry and saves it into a file. Returns false when either
the encoding failed or when the file couldn't be opened.
```

<a id="sym-422060"></a>

## draco::GltfEncoder::EncodeFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 61 · prototype

```
Status draco::GltfEncoder::EncodeFile(const T & geometry,const std::string & filename)
```

Комментарий исходника

```
Saves |geometry| into glTF 2.0 format. |filename| is the name of the
glTF file. The glTF bin file (if needed) will be named stem(|filename|) +
“.bin”. The other files (if needed) will be saved to basedir(|filename|).
If |filename| has the extension "glb" then |filename| will be written as a
glTF-Binary file. Otherwise |filename| will be written as non-binary glTF
file.
```

<a id="sym-422061"></a>

## draco::GltfEncoder::EncodeFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 68 · prototype

```
Status draco::GltfEncoder::EncodeFile(const T & geometry,const std::string & filename,const std::string & bin_filename)
```

Комментарий исходника

```
Saves |geometry| into glTF 2.0 format. |filename| is the name of the
glTF file. |bin_filename| is the name of the glTF bin file. The other
files (if needed) will be saved to basedir(|filename|). |bin_filename| will
be ignored if output is glTF-Binary.
```

<a id="sym-422062"></a>

## draco::GltfEncoder::EncodeFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 76 · prototype

```
Status draco::GltfEncoder::EncodeFile(const T & geometry,const std::string & filename,const std::string & bin_filename,const std::string & resource_dir)
```

Комментарий исходника

```
Saves |geometry| into glTF 2.0 format. |filename| is the name of the
glTF file. |bin_filename| is the name of the glTF bin file. The other
files will be saved to |resource_dir|. |bin_filename| and |resource_dir|
will be ignored if output is glTF-Binary.
```

<a id="sym-422063"></a>

## draco::GltfEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 82 · prototype

```
Status draco::GltfEncoder::EncodeToBuffer(const T & geometry,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes |geometry| to |out_buffer| in glTF 2.0 GLB format.
```

<a id="sym-422064"></a>

## draco::GltfEncoder::set_output_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 84 · function

```
void draco::GltfEncoder::set_output_type(OutputType type)
```

Выполняет присваивание output_type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в output_type_ значение type
```

<a id="sym-422065"></a>

## draco::GltfEncoder::output_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 85 · function

```
OutputType draco::GltfEncoder::output_type() const
```

AST · строки 85–85

```
85 Возвращает output_type_
```

<a id="sym-422066"></a>

## draco::GltfEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 95 · prototype

```
Status draco::GltfEncoder::EncodeToBuffer(const Mesh & mesh,class GltfAsset * gltf_asset,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes the mesh or the point cloud into a buffer.
```

<a id="sym-422067"></a>

## draco::GltfEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 97 · prototype

```
Status draco::GltfEncoder::EncodeToBuffer(const Scene & scene,class GltfAsset * gltf_asset,EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422068"></a>

## draco::GltfEncoder::SetJsonWriterMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 102 · prototype

```
void draco::GltfEncoder::SetJsonWriterMode(class GltfAsset * gltf_asset)
```

Комментарий исходника

```
Sets appropriate Json writer mode based on the provided |gltf_asset|
options.
```

<a id="sym-422069"></a>

## draco::GltfEncoder::WriteGltfFiles

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 108 · prototype

```
Status draco::GltfEncoder::WriteGltfFiles(const class GltfAsset & gltf_asset,const EncoderBuffer & buffer,const std::string & filename,const std::string & bin_filename,const std::string & resource_dir)
```

Комментарий исходника

```
Writes the ".gltf" and associted files. |gltf_asset| holds the glTF data.
|buffer| is the encoded glTF json data. |filename| is the name of the
".gltf" file. |bin_filename| is the name of the glTF bin file. The other
files will be saved to |resource_dir|.
```

<a id="sym-422070"></a>

## draco::GltfEncoder::WriteGlbFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 116 · prototype

```
Status draco::GltfEncoder::WriteGlbFile(const class GltfAsset & gltf_asset,const EncoderBuffer & json_data,const std::string & filename)
```

Комментарий исходника

```
Writes the ".glb" file. |gltf_asset| holds the glTF data. |json_data| is
the encoded glTF json data. |filename| is the name of the ".glb" file.
```

<a id="sym-422071"></a>

## draco::GltfEncoder::ProcessGlbFileChunks

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_encoder.h, строка 123 · prototype

```
Status draco::GltfEncoder::ProcessGlbFileChunks(const class GltfAsset & gltf_asset,const EncoderBuffer & json_data,const std::function<Status (const EncoderBuffer &)> & process_chunk) const
```

Комментарий исходника

```
Creates GLB file chunks and passes them to |process_chunk| function for
processing. |gltf_asset| holds the glTF data. |json_data| is the encoded
glTF json data.
```

<a id="sym-422072"></a>

## draco::GltfTestHelper::AddBoxMetaMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_test_helper.h, строка 31 · prototype

```
void draco::GltfTestHelper::AddBoxMetaMeshFeatures(Scene * scene)
```

Комментарий исходника

```
Adds various mesh feature ID sets (via attributes and via textures) and
structural metadata property table and property table schema to the box
|scene| loaded from the test file testdata/Box/glTF/Box.gltf.
```

<a id="sym-422073"></a>

## draco::GltfTestHelper::AddBoxMetaStructuralMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_test_helper.h, строка 32 · prototype

```
void draco::GltfTestHelper::AddBoxMetaStructuralMetadata(Scene * scene)
```

Реализация для этой записи пока не установлена.

<a id="sym-422074"></a>

## draco::GltfTestHelper::CheckBoxMetaMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_test_helper.h, строка 39 · prototype

```
void draco::GltfTestHelper::CheckBoxMetaMeshFeatures(const GeometryT & geometry,bool has_draco_compression)
```

Комментарий исходника

```
Checks the box |geometry| (draco::Mesh or draco::Scene) with  mesh features
loaded from one of these test files, with or without Draco compression:
1. testdata/BoxMeta/glTF/BoxMeta.gltf
2. testdata/BoxMetaDraco/glTF/BoxMetaDraco.gltf
```

<a id="sym-422075"></a>

## draco::GltfTestHelper::CheckBoxMetaStructuralMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_test_helper.h, строка 46 · function

```
void draco::GltfTestHelper::CheckBoxMetaStructuralMetadata(const GeometryT & geometry)
```

AST · строки 46–48

```
47 Вызывает CheckBoxMetaStructuralMetadata(geometry.GetStructuralMetadata())
```

<a id="sym-422076"></a>

## draco::GltfTestHelper::CheckBoxMetaMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_test_helper.h, строка 51 · prototype

```
void draco::GltfTestHelper::CheckBoxMetaMeshFeatures(const Mesh & mesh,const TextureLibrary & texture_lib,bool has_draco_compression)
```

Реализация для этой записи пока не установлена.

<a id="sym-422077"></a>

## draco::GltfTestHelper::CheckBoxMetaStructuralMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_test_helper.h, строка 54 · prototype

```
void draco::GltfTestHelper::CheckBoxMetaStructuralMetadata(const StructuralMetadata & structural_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422078"></a>

## draco::GltfValue::GltfValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 32 · function

```
draco::GltfValue::GltfValue(int8_t value)
```

AST · строки 32–33

```
33 Инициализирует — : type_(INT), value_int_(value), value_double_(-1.0)
33 Пустое тело функции.
```

<a id="sym-422079"></a>

## draco::GltfValue::GltfValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 35 · function

```
draco::GltfValue::GltfValue(uint8_t value)
```

AST · строки 35–36

```
36 Инициализирует — : type_(INT), value_int_(value), value_double_(-1.0)
36 Пустое тело функции.
```

<a id="sym-422080"></a>

## draco::GltfValue::GltfValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 38 · function

```
draco::GltfValue::GltfValue(int16_t value)
```

AST · строки 38–39

```
39 Инициализирует — : type_(INT), value_int_(value), value_double_(-1.0)
39 Пустое тело функции.
```

<a id="sym-422081"></a>

## draco::GltfValue::GltfValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 41 · function

```
draco::GltfValue::GltfValue(uint16_t value)
```

AST · строки 41–42

```
42 Инициализирует — : type_(INT), value_int_(value), value_double_(-1.0)
42 Пустое тело функции.
```

<a id="sym-422082"></a>

## draco::GltfValue::GltfValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 44 · function

```
draco::GltfValue::GltfValue(uint32_t value)
```

AST · строки 44–45

```
45 Инициализирует — : type_(INT), value_int_(value), value_double_(-1.0)
45 Пустое тело функции.
```

<a id="sym-422083"></a>

## draco::GltfValue::GltfValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 47 · function

```
draco::GltfValue::GltfValue(float value)
```

AST · строки 47–48

```
48 Инициализирует — : type_(DOUBLE), value_int_(-1), value_double_(value)
48 Пустое тело функции.
```

<a id="sym-422084"></a>

## draco::Indent::Indent

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 61 · prototype

```
draco::Indent::Indent()
```

Реализация для этой записи пока не установлена.

<a id="sym-422085"></a>

## draco::Indent::Increase

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 63 · prototype

```
void draco::Indent::Increase()
```

Реализация для этой записи пока не установлена.

<a id="sym-422086"></a>

## draco::Indent::Decrease

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 64 · prototype

```
void draco::Indent::Decrease()
```

Реализация для этой записи пока не установлена.

<a id="sym-422087"></a>

## draco::JsonWriter::JsonWriter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 80 · function

```
draco::JsonWriter::JsonWriter()
```

AST · строки 80–81

```
81 Инициализирует — : last_type_(START), mode_(READABLE), indent_(*this), separator_(*this)
81 Пустое тело функции.
```

<a id="sym-422088"></a>

## draco::JsonWriter::SetMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 82 · function

```
void draco::JsonWriter::SetMode(Mode mode)
```

Выполняет присваивание mode_ из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в mode_ значение mode
```

<a id="sym-422089"></a>

## draco::JsonWriter::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 85 · prototype

```
void draco::JsonWriter::Reset()
```

Комментарий исходника

```
Clear the stringstream and set last type to START.
```

<a id="sym-422090"></a>

## draco::JsonWriter::BeginObject

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 88 · prototype

```
void draco::JsonWriter::BeginObject()
```

Комментарий исходника

```
Every call to BeginObject should have a matching call to EndObject.
```

<a id="sym-422091"></a>

## draco::JsonWriter::BeginObject

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 89 · prototype

```
void draco::JsonWriter::BeginObject(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-422092"></a>

## draco::JsonWriter::EndObject

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 90 · prototype

```
void draco::JsonWriter::EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-422093"></a>

## draco::JsonWriter::BeginArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 93 · prototype

```
void draco::JsonWriter::BeginArray(const std::string & name)
```

Комментарий исходника

```
Every call to BeginArray should have a matching call to EndArray.
```

<a id="sym-422094"></a>

## draco::JsonWriter::EndArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 94 · prototype

```
void draco::JsonWriter::EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-422095"></a>

## draco::JsonWriter::OutputValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 97 · function

```
void draco::JsonWriter::OutputValue(const T & value)
```

AST · строки 97–100

```
98 Вызывает FinishPreviousLine(VALUE)
99 Операция — o_ << indent_ << std::setprecision(17) << value
```

<a id="sym-422096"></a>

## draco::JsonWriter::OutputValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 102 · function

```
void draco::JsonWriter::OutputValue(const bool & value)
```

AST · строки 102–105

```
103 Вызывает FinishPreviousLine(VALUE)
104 Операция — o_ << indent_ << ToString(value)
```

<a id="sym-422097"></a>

## draco::JsonWriter::OutputValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 107 · function

```
void draco::JsonWriter::OutputValue(const std::string & name)
```

AST · строки 107–111

```
108 Объявляет — const std::string escaped_name = EscapeJsonSpecialCharacters(name);
109 Вызывает FinishPreviousLine(VALUE)
110 Операция — o_ << indent_ << "\"" << escaped_name << "\""
```

<a id="sym-422098"></a>

## draco::JsonWriter::OutputValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 113 · function

```
void draco::JsonWriter::OutputValue(const std::string & name,const std::string & value)
```

AST · строки 113–119

```
114 Объявляет — const std::string escaped_name = EscapeJsonSpecialCharacters(name);
115 Объявляет — const std::string escaped_value = EscapeJsonSpecialCharacters(value);
116 Вызывает FinishPreviousLine(VALUE)
117 Операция — o_ << indent_ << "\"" << escaped_name << "\":" << separator_ << "\"" << escaped_value << "\""
```

<a id="sym-422099"></a>

## draco::JsonWriter::OutputValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 121 · function

```
void draco::JsonWriter::OutputValue(const std::string & name,const char * value)
```

AST · строки 121–127

```
122 Объявляет — const std::string escaped_name = EscapeJsonSpecialCharacters(name);
123 Объявляет — const std::string escaped_value = EscapeJsonSpecialCharacters(value);
124 Вызывает FinishPreviousLine(VALUE)
125 Операция — o_ << indent_ << "\"" << escaped_name << "\":" << separator_ << "\"" << escaped_value << "\""
```

<a id="sym-422100"></a>

## draco::JsonWriter::OutputValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 130 · function

```
void draco::JsonWriter::OutputValue(const std::string & name,const T & value)
```

AST · строки 130–134

```
131 Объявляет — const std::string escaped_name = EscapeJsonSpecialCharacters(name);
132 Вызывает FinishPreviousLine(VALUE)
133 Операция — o_ << indent_ << "\"" << escaped_name << "\":" << separator_ << value
```

<a id="sym-422101"></a>

## draco::JsonWriter::OutputValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 136 · function

```
void draco::JsonWriter::OutputValue(const std::string & name,const bool & value)
```

AST · строки 136–141

```
137 Объявляет — const std::string escaped_name = EscapeJsonSpecialCharacters(name);
138 Вызывает FinishPreviousLine(VALUE)
139 Операция — o_ << indent_ << "\"" << escaped_name << "\":" << separator_ << ToString(value)
```

<a id="sym-422102"></a>

## draco::JsonWriter::MoveData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 144 · prototype

```
std::string draco::JsonWriter::MoveData()
```

Комментарий исходника

```
Return the current output and then clear the stringstream.
```

<a id="sym-422103"></a>

## draco::JsonWriter::FinishPreviousLine

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 148 · prototype

```
void draco::JsonWriter::FinishPreviousLine(OutputType curr_type)
```

Комментарий исходника

```
Check if a comma needs to be added to the output and then add a new line.
```

<a id="sym-422104"></a>

## draco::JsonWriter::EscapeCharacter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 151 · prototype

```
std::string draco::JsonWriter::EscapeCharacter(const std::string & str,const char character)
```

Комментарий исходника

```
Returns a string escaping all instances of |character| in |str|.
```

<a id="sym-422105"></a>

## draco::JsonWriter::EscapeJsonSpecialCharacters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 155 · prototype

```
std::string draco::JsonWriter::EscapeJsonSpecialCharacters(const std::string & str)
```

Комментарий исходника

```
Returns a string escaping all of the Json special characters in |str|.
Carriage return is not handled.
```

<a id="sym-422106"></a>

## draco::JsonWriter::ToString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 158 · function

```
std::string draco::JsonWriter::ToString(bool value)
```

AST · строки 158–158

```
158 Возвращает value ? "true" : "false"
```

<a id="sym-422107"></a>

## draco::JsonWriter::IndentWrapper::IndentWrapper

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 162 · function

```
draco::JsonWriter::IndentWrapper::IndentWrapper(const JsonWriter & writer)
```

AST · строки 162–162

```
162 Инициализирует — : writer(writer)
162 Пустое тело функции.
```

<a id="sym-422108"></a>

## draco::JsonWriter::Separator::Separator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/gltf_utils.h, строка 170 · function

```
draco::JsonWriter::Separator::Separator(const JsonWriter & writer)
```

AST · строки 170–170

```
170 Инициализирует — : writer(writer)
170 Пустое тело функции.
```

<a id="sym-422109"></a>

## draco::WriteMeshIntoStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/mesh_io.h, строка 26 · function

```
OutStreamT draco::WriteMeshIntoStream(const Mesh * mesh,OutStreamT && os,MeshEncoderMethod method,const EncoderOptions & options)
```

AST · строки 26–42

```
29 Объявляет — EncoderBuffer buffer;
30 Объявляет — EncoderOptions local_options = options;
31 Объявляет — ExpertEncoder encoder(*mesh);
32 Вызывает encoder.Reset(local_options)
33 Вызывает encoder.SetEncodingMethod(method)
34 Если (!encoder.EncodeToBuffer(&buffer).ok())
35   Вызывает os.setstate(std::ios_base::badbit)
36   Возвращает os
39 Вызывает os.write(static_cast<const char *>(buffer.data()), buffer.size())
41 Возвращает os
```

<a id="sym-422110"></a>

## draco::WriteMeshIntoStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/mesh_io.h, строка 45 · function

```
OutStreamT draco::WriteMeshIntoStream(const Mesh * mesh,OutStreamT && os,MeshEncoderMethod method)
```

AST · строки 45–49

```
47 Объявляет — const EncoderOptions options = EncoderOptions::CreateDefaultOptions();
48 Возвращает WriteMeshIntoStream(mesh, os, method, options)
```

<a id="sym-422111"></a>

## draco::WriteMeshIntoStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/mesh_io.h, строка 52 · function

```
OutStreamT & draco::WriteMeshIntoStream(const Mesh * mesh,OutStreamT && os)
```

Возвращает результат WriteMeshIntoStream с аргументами mesh, os, MESH_EDGEBREAKER_ENCODING. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–54

```
53 Возвращает WriteMeshIntoStream(mesh, os, MESH_EDGEBREAKER_ENCODING)
```

<a id="sym-422112"></a>

## draco::ReadMeshFromStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/mesh_io.h, строка 57 · function

```
InStreamT & draco::ReadMeshFromStream(std::unique_ptr<Mesh> * mesh,InStreamT && is)
```

Границы Ctags · строки 57–77

```
59 Объявляет — const auto start_pos = is.tellg();
60 Вызывает is.seekg(0, std::ios::end)
61 Объявляет — const std::streampos is_size = is.tellg() - start_pos;
62 Вызывает is.seekg(start_pos)
63 Объявляет — std::vector<char> data(is_size);
64 Вызывает is.read(&data[0], is_size)
67 Объявляет — DecoderBuffer buffer;
68 Вызывает buffer.Init(&data[0], data.size())
69 Объявляет — Decoder decoder;
70 Объявляет — auto statusor = decoder.DecodeMeshFromBuffer(&buffer);
71 Записывает в *mesh значение std::move(statusor).value()
72 Если (!statusor.ok() || *mesh == nullptr)
73   Вызывает is.setstate(std::ios_base::badbit)
76 Возвращает is
```

<a id="sym-422113"></a>

## draco::ReadMeshFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/mesh_io.h, строка 84 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::ReadMeshFromFile(const std::string & file_name)
```

Употребления имени в той же области · [строка 61](symbols-0422.md#sym-421790) · [строка 66](symbols-0422.md#sym-421791) · [строка 71](symbols-0422.md#sym-421792)

Комментарий исходника

```
Reads a mesh from a file. The function automatically chooses the correct
decoder based on the extension of the files. Currently, .obj and .ply files
are supported. Other file extensions are processed by the default
draco::MeshDecoder.
Returns nullptr with an error status if the decoding failed.
```

<a id="sym-422114"></a>

## draco::ReadMeshFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/mesh_io.h, строка 90 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::ReadMeshFromFile(const std::string & file_name,bool use_metadata)
```

Употребления имени в той же области · [строка 61](symbols-0422.md#sym-421790) · [строка 66](symbols-0422.md#sym-421791) · [строка 71](symbols-0422.md#sym-421792)

Комментарий исходника

```
Reads a mesh from a file. The function does the same thing as the previous
one except using metadata to encode additional information when
|use_metadata| is set to true.
Returns nullptr with an error status if the decoding failed.
```

<a id="sym-422115"></a>

## draco::ReadMeshFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/mesh_io.h, строка 99 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::ReadMeshFromFile(const std::string & file_name,const Options & options)
```

Употребления имени в той же области · [строка 61](symbols-0422.md#sym-421790) · [строка 66](symbols-0422.md#sym-421791) · [строка 71](symbols-0422.md#sym-421792)

Комментарий исходника

```
Reads a mesh from a file. Reading is configured with |options|:
use_metadata  : Read obj file info like material names and object names into
metadata. Default is false.
The second form returns the files associated with the mesh via the
|mesh_files| argument.
Returns nullptr with an error status if the decoding failed.
```

<a id="sym-422116"></a>

## draco::ReadMeshFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/mesh_io.h, строка 101 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::ReadMeshFromFile(const std::string & file_name,const Options & options,std::vector<std::string> * mesh_files)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 61](symbols-0422.md#sym-421790) · [строка 66](symbols-0422.md#sym-421791) · [строка 71](symbols-0422.md#sym-421792)

<a id="sym-422117"></a>

## draco::ObjDecoder::ObjDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 34 · prototype

```
draco::ObjDecoder::ObjDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-422118"></a>

## draco::ObjDecoder::DecodeFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 39 · prototype

```
Status draco::ObjDecoder::DecodeFromFile(const std::string & file_name,Mesh * out_mesh)
```

Комментарий исходника

```
Decodes an obj file stored in the input file.
Optional argument |mesh_files| will be populated with all paths to files
relevant to the loaded mesh.
```

<a id="sym-422119"></a>

## draco::ObjDecoder::DecodeFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 40 · prototype

```
Status draco::ObjDecoder::DecodeFromFile(const std::string & file_name,Mesh * out_mesh,std::vector<std::string> * mesh_files)
```

Реализация для этой записи пока не установлена.

<a id="sym-422120"></a>

## draco::ObjDecoder::DecodeFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 43 · prototype

```
Status draco::ObjDecoder::DecodeFromFile(const std::string & file_name,PointCloud * out_point_cloud)
```

Реализация для этой записи пока не установлена.

<a id="sym-422121"></a>

## draco::ObjDecoder::DecodeFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 46 · prototype

```
Status draco::ObjDecoder::DecodeFromBuffer(DecoderBuffer * buffer,Mesh * out_mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-422122"></a>

## draco::ObjDecoder::DecodeFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 47 · prototype

```
Status draco::ObjDecoder::DecodeFromBuffer(DecoderBuffer * buffer,PointCloud * out_point_cloud)
```

Реализация для этой записи пока не установлена.

<a id="sym-422123"></a>

## draco::ObjDecoder::set_deduplicate_input_values

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 53 · function

```
void draco::ObjDecoder::set_deduplicate_input_values(bool v)
```

Выполняет присваивание deduplicate_input_values_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в deduplicate_input_values_ значение v
```

<a id="sym-422124"></a>

## draco::ObjDecoder::set_use_metadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 56 · function

```
void draco::ObjDecoder::set_use_metadata(bool flag)
```

Выполняет присваивание use_metadata_ из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в use_metadata_ значение flag
```

<a id="sym-422125"></a>

## draco::ObjDecoder::set_preserve_polygons

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 58 · function

```
void draco::ObjDecoder::set_preserve_polygons(bool flag)
```

Выполняет присваивание preserve_polygons_ из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в preserve_polygons_ значение flag
```

<a id="sym-422126"></a>

## draco::ObjDecoder::DecodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 61 · prototype

```
Status draco::ObjDecoder::DecodeInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-422127"></a>

## draco::ObjDecoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 62 · function

```
DecoderBuffer * draco::ObjDecoder::buffer()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 62–62

```
62 Возвращает &buffer_
```

<a id="sym-422128"></a>

## draco::ObjDecoder::ResetCounters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 66 · prototype

```
void draco::ObjDecoder::ResetCounters()
```

Комментарий исходника

```
Resets internal counters for attributes and faces.
```

<a id="sym-422129"></a>

## draco::ObjDecoder::ParseDefinition

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 71 · prototype

```
bool draco::ObjDecoder::ParseDefinition(Status * status)
```

Комментарий исходника

```
Parses the next mesh property definition (position, tex coord, normal, or
face). If the parsed data is unrecognized, it will be skipped.
Returns false when the end of file was reached.
```

<a id="sym-422130"></a>

## draco::ObjDecoder::ParseVertexPosition

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 76 · prototype

```
bool draco::ObjDecoder::ParseVertexPosition(Status * status)
```

Комментарий исходника

```
Attempts to parse definition of position, normal, tex coord, or face
respectively.
Returns false when the parsed data didn't contain the given definition.
```

<a id="sym-422131"></a>

## draco::ObjDecoder::ParseNormal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 77 · prototype

```
bool draco::ObjDecoder::ParseNormal(Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-422132"></a>

## draco::ObjDecoder::ParseTexCoord

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 78 · prototype

```
bool draco::ObjDecoder::ParseTexCoord(Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-422133"></a>

## draco::ObjDecoder::ParseFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 79 · prototype

```
bool draco::ObjDecoder::ParseFace(Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-422134"></a>

## draco::ObjDecoder::ParseMaterialLib

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 80 · prototype

```
bool draco::ObjDecoder::ParseMaterialLib(Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-422135"></a>

## draco::ObjDecoder::ParseMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 81 · prototype

```
bool draco::ObjDecoder::ParseMaterial(Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-422136"></a>

## draco::ObjDecoder::ParseObject

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 82 · prototype

```
bool draco::ObjDecoder::ParseObject(Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-422137"></a>

## draco::ObjDecoder::ParseVertexIndices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 86 · prototype

```
bool draco::ObjDecoder::ParseVertexIndices(std::array<int32_t,3> * out_indices)
```

Комментарий исходника

```
Parses triplet of position, tex coords and normal indices.
Returns false on error.
```

<a id="sym-422138"></a>

## draco::ObjDecoder::MapPointToVertexIndices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 90 · prototype

```
void draco::ObjDecoder::MapPointToVertexIndices(PointIndex vert_id,const std::array<int32_t,3> & indices)
```

Комментарий исходника

```
Maps specified point index to the parsed vertex indices (triplet of
position, texture coordinate, and normal indices) .
```

<a id="sym-422139"></a>

## draco::ObjDecoder::ParseMaterialFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 94 · prototype

```
bool draco::ObjDecoder::ParseMaterialFile(const std::string & file_name,Status * status)
```

Комментарий исходника

```
Parses material file definitions from a separate file.
```

<a id="sym-422140"></a>

## draco::ObjDecoder::ParseMaterialFileDefinition

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 95 · prototype

```
bool draco::ObjDecoder::ParseMaterialFileDefinition(Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-422141"></a>

## draco::ObjDecoder::Triangulate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 98 · prototype

```
int draco::ObjDecoder::Triangulate(int tri_index,int tri_corner)
```

Комментарий исходника

```
Methods related to polygon triangulation and preservation.
```

<a id="sym-422142"></a>

## draco::ObjDecoder::IsNewEdge

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_decoder.h, строка 99 · prototype

```
bool draco::ObjDecoder::IsNewEdge(int tri_count,int tri_index,int tri_corner)
```

Реализация для этой записи пока не установлена.

<a id="sym-422143"></a>

## draco::ObjEncoder::ObjEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 30 · prototype

```
draco::ObjEncoder::ObjEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-422144"></a>

## draco::ObjEncoder::EncodeToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 35 · prototype

```
bool draco::ObjEncoder::EncodeToFile(const PointCloud & pc,const std::string & file_name)
```

Комментарий исходника

```
Encodes the mesh or a point cloud  and saves it into a file.
Returns false when either the encoding failed or when the file couldn't be
opened.
```

<a id="sym-422145"></a>

## draco::ObjEncoder::EncodeToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 36 · prototype

```
bool draco::ObjEncoder::EncodeToFile(const Mesh & mesh,const std::string & file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-422146"></a>

## draco::ObjEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 39 · prototype

```
bool draco::ObjEncoder::EncodeToBuffer(const PointCloud & pc,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes the mesh or the point cloud into a buffer.
```

<a id="sym-422147"></a>

## draco::ObjEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 40 · prototype

```
bool draco::ObjEncoder::EncodeToBuffer(const Mesh & mesh,EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422148"></a>

## draco::ObjEncoder::EncodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 43 · prototype

```
bool draco::ObjEncoder::EncodeInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-422149"></a>

## draco::ObjEncoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 44 · function

```
EncoderBuffer * draco::ObjEncoder::buffer() const
```

AST · строки 44–44

```
44 Возвращает out_buffer_
```

<a id="sym-422150"></a>

## draco::ObjEncoder::ExitAndCleanup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 45 · prototype

```
bool draco::ObjEncoder::ExitAndCleanup(bool return_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-422151"></a>

## draco::ObjEncoder::GetAddedEdges

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 50 · prototype

```
bool draco::ObjEncoder::GetAddedEdges()
```

Реализация для этой записи пока не установлена.

<a id="sym-422152"></a>

## draco::ObjEncoder::GetSubObjects

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 51 · prototype

```
bool draco::ObjEncoder::GetSubObjects()
```

Реализация для этой записи пока не установлена.

<a id="sym-422153"></a>

## draco::ObjEncoder::EncodeMaterialFileName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 52 · prototype

```
bool draco::ObjEncoder::EncodeMaterialFileName()
```

Реализация для этой записи пока не установлена.

<a id="sym-422154"></a>

## draco::ObjEncoder::EncodePositions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 53 · prototype

```
bool draco::ObjEncoder::EncodePositions()
```

Реализация для этой записи пока не установлена.

<a id="sym-422155"></a>

## draco::ObjEncoder::EncodeTextureCoordinates

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 54 · prototype

```
bool draco::ObjEncoder::EncodeTextureCoordinates()
```

Реализация для этой записи пока не установлена.

<a id="sym-422156"></a>

## draco::ObjEncoder::EncodeNormals

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 55 · prototype

```
bool draco::ObjEncoder::EncodeNormals()
```

Реализация для этой записи пока не установлена.

<a id="sym-422157"></a>

## draco::ObjEncoder::EncodeFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 56 · prototype

```
bool draco::ObjEncoder::EncodeFaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-422158"></a>

## draco::ObjEncoder::EncodePolygonalFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 57 · prototype

```
bool draco::ObjEncoder::EncodePolygonalFaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-422159"></a>

## draco::ObjEncoder::EncodeFaceAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 58 · prototype

```
bool draco::ObjEncoder::EncodeFaceAttributes(FaceIndex face_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-422160"></a>

## draco::ObjEncoder::EncodeSubObject

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 59 · prototype

```
bool draco::ObjEncoder::EncodeSubObject(FaceIndex face_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-422161"></a>

## draco::ObjEncoder::EncodeMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 60 · prototype

```
bool draco::ObjEncoder::EncodeMaterial(FaceIndex face_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-422162"></a>

## draco::ObjEncoder::EncodeFaceCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 61 · prototype

```
bool draco::ObjEncoder::EncodeFaceCorner(FaceIndex face_id,int local_corner_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-422163"></a>

## draco::ObjEncoder::EncodeFaceCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 62 · prototype

```
bool draco::ObjEncoder::EncodeFaceCorner(PointIndex vert_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422164"></a>

## draco::ObjEncoder::EncodeFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 64 · prototype

```
void draco::ObjEncoder::EncodeFloat(float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-422165"></a>

## draco::ObjEncoder::EncodeFloatList

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 65 · prototype

```
void draco::ObjEncoder::EncodeFloatList(float * vals,int num_vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-422166"></a>

## draco::ObjEncoder::EncodeInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 66 · prototype

```
void draco::ObjEncoder::EncodeInt(int32_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-422167"></a>

## draco::ObjEncoder::IsNewEdge

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 67 · prototype

```
bool draco::ObjEncoder::IsNewEdge(const CornerTable & ct,CornerIndex ci) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422168"></a>

## draco::ObjEncoder::FindOriginalFaceEdges

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/obj_encoder.h, строка 68 · prototype

```
void draco::ObjEncoder::FindOriginalFaceEdges(FaceIndex face_index,const CornerTable & corner_table,std::vector<bool> * triangle_visited,PolygonEdges * polygon_edges)
```

Реализация для этой записи пока не установлена.

<a id="sym-422169"></a>

## draco::parser::SkipCharacters

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 24 · prototype

```
void draco::parser::SkipCharacters(DecoderBuffer * buffer,const char * skip_chars)
```

Комментарий исходника

```
Skips to first character not included in |skip_chars|.
```

<a id="sym-422170"></a>

## draco::parser::SkipWhitespace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 27 · prototype

```
void draco::parser::SkipWhitespace(DecoderBuffer * buffer)
```

Комментарий исходника

```
Skips any whitespace until a regular character is reached.
```

<a id="sym-422171"></a>

## draco::parser::PeekWhitespace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 31 · prototype

```
bool draco::parser::PeekWhitespace(DecoderBuffer * buffer,bool * end_reached)
```

Комментарий исходника

```
Returns true if the next character is a whitespace.
|end_reached| is set to true when the end of the stream is reached.
```

<a id="sym-422172"></a>

## draco::parser::SkipLine

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 34 · prototype

```
void draco::parser::SkipLine(DecoderBuffer * buffer)
```

Комментарий исходника

```
Skips all characters until the end of the line.
```

<a id="sym-422173"></a>

## draco::parser::ParseFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 37 · prototype

```
bool draco::parser::ParseFloat(DecoderBuffer * buffer,float * value)
```

Комментарий исходника

```
Parses signed floating point number or returns false on error.
```

<a id="sym-422174"></a>

## draco::parser::ParseSignedInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 40 · prototype

```
bool draco::parser::ParseSignedInt(DecoderBuffer * buffer,int32_t * value)
```

Комментарий исходника

```
Parses a signed integer (can be preceded by '-' or '+' characters.
```

<a id="sym-422175"></a>

## draco::parser::ParseUnsignedInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 44 · prototype

```
bool draco::parser::ParseUnsignedInt(DecoderBuffer * buffer,uint32_t * value)
```

Комментарий исходника

```
Parses an unsigned integer. It cannot be preceded by '-' or '+'
characters.
```

<a id="sym-422176"></a>

## draco::parser::GetSignValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 49 · prototype

```
int draco::parser::GetSignValue(char c)
```

Комментарий исходника

```
Returns -1 if c == '-'.
Returns +1 if c == '+'.
Returns 0 otherwise.
```

<a id="sym-422177"></a>

## draco::parser::ParseString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 52 · prototype

```
bool draco::parser::ParseString(DecoderBuffer * buffer,std::string * out_string)
```

Комментарий исходника

```
Parses a string until a whitespace or end of file is reached.
```

<a id="sym-422178"></a>

## draco::parser::ParseLine

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 55 · prototype

```
void draco::parser::ParseLine(DecoderBuffer * buffer,std::string * out_string)
```

Комментарий исходника

```
Parses the entire line into the buffer (excluding the new line characters).
```

<a id="sym-422179"></a>

## draco::parser::ParseLineIntoDecoderBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 58 · prototype

```
DecoderBuffer draco::parser::ParseLineIntoDecoderBuffer(DecoderBuffer * buffer)
```

Комментарий исходника

```
Parses line and stores into a new decoder buffer.
```

<a id="sym-422180"></a>

## draco::parser::ToLower

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/parser_utils.h, строка 61 · prototype

```
std::string draco::parser::ToLower(const std::string & str)
```

Комментарий исходника

```
Returns a string with all characters converted to lower case.
```

<a id="sym-422181"></a>

## draco::PlyDecoder::PlyDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 36 · prototype

```
draco::PlyDecoder::PlyDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-422182"></a>

## draco::PlyDecoder::DecodeFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 39 · prototype

```
Status draco::PlyDecoder::DecodeFromFile(const std::string & file_name,Mesh * out_mesh)
```

Комментарий исходника

```
Decodes an obj file stored in the input file.
```

<a id="sym-422183"></a>

## draco::PlyDecoder::DecodeFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 40 · prototype

```
Status draco::PlyDecoder::DecodeFromFile(const std::string & file_name,PointCloud * out_point_cloud)
```

Реализация для этой записи пока не установлена.

<a id="sym-422184"></a>

## draco::PlyDecoder::DecodeFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 43 · prototype

```
Status draco::PlyDecoder::DecodeFromBuffer(DecoderBuffer * buffer,Mesh * out_mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-422185"></a>

## draco::PlyDecoder::DecodeFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 44 · prototype

```
Status draco::PlyDecoder::DecodeFromBuffer(DecoderBuffer * buffer,PointCloud * out_point_cloud)
```

Реализация для этой записи пока не установлена.

<a id="sym-422186"></a>

## draco::PlyDecoder::DecodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 47 · prototype

```
Status draco::PlyDecoder::DecodeInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-422187"></a>

## draco::PlyDecoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 48 · function

```
DecoderBuffer * draco::PlyDecoder::buffer()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 48–48

```
48 Возвращает &buffer_
```

<a id="sym-422188"></a>

## draco::PlyDecoder::DecodeFaceData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 51 · prototype

```
Status draco::PlyDecoder::DecodeFaceData(const PlyElement * face_element)
```

Реализация для этой записи пока не установлена.

<a id="sym-422189"></a>

## draco::PlyDecoder::DecodeVertexData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 52 · prototype

```
Status draco::PlyDecoder::DecodeVertexData(const PlyElement * vertex_element)
```

Реализация для этой записи пока не установлена.

<a id="sym-422190"></a>

## draco::PlyDecoder::ReadPropertiesToAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_decoder.h, строка 55 · prototype

```
bool draco::PlyDecoder::ReadPropertiesToAttribute(const std::vector<const PlyProperty * > & properties,PointAttribute * attribute,int num_vertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-422191"></a>

## draco::PlyEncoder::PlyEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 26 · prototype

```
draco::PlyEncoder::PlyEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-422192"></a>

## draco::PlyEncoder::EncodeToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 31 · prototype

```
bool draco::PlyEncoder::EncodeToFile(const PointCloud & pc,const std::string & file_name)
```

Комментарий исходника

```
Encodes the mesh or a point cloud  and saves it into a file.
Returns false when either the encoding failed or when the file couldn't be
opened.
```

<a id="sym-422193"></a>

## draco::PlyEncoder::EncodeToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 32 · prototype

```
bool draco::PlyEncoder::EncodeToFile(const Mesh & mesh,const std::string & file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-422194"></a>

## draco::PlyEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 35 · prototype

```
bool draco::PlyEncoder::EncodeToBuffer(const PointCloud & pc,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes the mesh or the point cloud into a buffer.
```

<a id="sym-422195"></a>

## draco::PlyEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 36 · prototype

```
bool draco::PlyEncoder::EncodeToBuffer(const Mesh & mesh,EncoderBuffer * out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422196"></a>

## draco::PlyEncoder::EncodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 39 · prototype

```
bool draco::PlyEncoder::EncodeInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-422197"></a>

## draco::PlyEncoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 40 · function

```
EncoderBuffer * draco::PlyEncoder::buffer() const
```

AST · строки 40–40

```
40 Возвращает out_buffer_
```

<a id="sym-422198"></a>

## draco::PlyEncoder::ExitAndCleanup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 41 · prototype

```
bool draco::PlyEncoder::ExitAndCleanup(bool return_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-422199"></a>

## draco::PlyEncoder::GetAttributeDataType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_encoder.h, строка 44 · prototype

```
const char * draco::PlyEncoder::GetAttributeDataType(int attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-422200"></a>

## draco::PlyPropertyReader::PlyPropertyReader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 29 · function

```
draco::PlyPropertyReader::PlyPropertyReader(const PlyProperty * property)
```

AST · строки 29–76

```
30 Инициализирует — : property_(property)
32 Выбор ветви — switch (property->data_type())
33   Ветка DT_UINT8
34     Записывает в convert_value_func_ значение [=](int val_id) { return this->ConvertValue<uint8_t>(val_id); }
37     Выходит из ближайшего цикла или switch — break;
38   Ветка DT_INT8
39     Записывает в convert_value_func_ значение [=](int val_id) { return this->ConvertValue<int8_t>(val_id); }
42     Выходит из ближайшего цикла или switch — break;
43   Ветка DT_UINT16
44     Записывает в convert_value_func_ значение [=](int val_id) { return this->ConvertValue<uint16_t>(val_id); }
47     Выходит из ближайшего цикла или switch — break;
48   Ветка DT_INT16
49     Записывает в convert_value_func_ значение [=](int val_id) { return this->ConvertValue<int16_t>(val_id); }
52     Выходит из ближайшего цикла или switch — break;
53   Ветка DT_UINT32
54     Записывает в convert_value_func_ значение [=](int val_id) { return this->ConvertValue<uint32_t>(val_id); }
57     Выходит из ближайшего цикла или switch — break;
58   Ветка DT_INT32
59     Записывает в convert_value_func_ значение [=](int val_id) { return this->ConvertValue<int32_t>(val_id); }
62     Выходит из ближайшего цикла или switch — break;
63   Ветка DT_FLOAT32
64     Записывает в convert_value_func_ значение [=](int val_id) { return this->ConvertValue<float>(val_id); }
67     Выходит из ближайшего цикла или switch — break;
68   Ветка DT_FLOAT64
69     Записывает в convert_value_func_ значение [=](int val_id) { return this->ConvertValue<double>(val_id); }
72     Выходит из ближайшего цикла или switch — break;
73   Ветка default
74     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-422201"></a>

## draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50102

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 34 · function

```
draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50102(int val_id)
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — [=]
35 Возвращает this->ConvertValue<uint8_t>(val_id)
```

<a id="sym-422202"></a>

## draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50202

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 39 · function

```
draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50202(int val_id)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — [=]
40 Возвращает this->ConvertValue<int8_t>(val_id)
```

<a id="sym-422203"></a>

## draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50302

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 44 · function

```
draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50302(int val_id)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — [=]
45 Возвращает this->ConvertValue<uint16_t>(val_id)
```

<a id="sym-422204"></a>

## draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50402

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 49 · function

```
draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50402(int val_id)
```

Лямбда AST · строки 49–51

```
49 Захват лямбды — [=]
50 Возвращает this->ConvertValue<int16_t>(val_id)
```

<a id="sym-422205"></a>

## draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50502

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 54 · function

```
draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50502(int val_id)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — [=]
55 Возвращает this->ConvertValue<uint32_t>(val_id)
```

<a id="sym-422206"></a>

## draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50602

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 59 · function

```
draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50602(int val_id)
```

Лямбда AST · строки 59–61

```
59 Захват лямбды — [=]
60 Возвращает this->ConvertValue<int32_t>(val_id)
```

<a id="sym-422207"></a>

## draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50702

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 64 · function

```
draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50702(int val_id)
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — [=]
65 Возвращает this->ConvertValue<float>(val_id)
```

<a id="sym-422208"></a>

## draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50802

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 69 · function

```
draco::PlyPropertyReader::PlyPropertyReader::__anon8d3e05a50802(int val_id)
```

Лямбда AST · строки 69–71

```
69 Захват лямбды — [=]
70 Возвращает this->ConvertValue<double>(val_id)
```

<a id="sym-422209"></a>

## draco::PlyPropertyReader::ReadValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 78 · function

```
ReadTypeT draco::PlyPropertyReader::ReadValue(int value_id) const
```

Возвращает результат convert_value_func_ с аргументами value_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает convert_value_func_(value_id)
```

<a id="sym-422210"></a>

## draco::PlyPropertyReader::ConvertValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_reader.h, строка 84 · function

```
ReadTypeT draco::PlyPropertyReader::ConvertValue(int value_id) const
```

AST · строки 84–88

```
85 Объявляет — const void *const address = property_->GetDataEntryAddress(value_id);
86 Объявляет — const SourceTypeT src_val = *reinterpret_cast<const SourceTypeT *>(address);
87 Возвращает static_cast<ReadTypeT>(src_val)
```

<a id="sym-422211"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 29 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter(PlyProperty * property)
```

AST · строки 29–75

```
29 Инициализирует — : property_(property)
31 Выбор ветви — switch (property->data_type())
32   Ветка DT_UINT8
33     Записывает в convert_value_func_ значение [=](WriteTypeT val) { return this->ConvertValue<uint8_t>(val); }
36     Выходит из ближайшего цикла или switch — break;
37   Ветка DT_INT8
38     Записывает в convert_value_func_ значение [=](WriteTypeT val) { return this->ConvertValue<int8_t>(val); }
41     Выходит из ближайшего цикла или switch — break;
42   Ветка DT_UINT16
43     Записывает в convert_value_func_ значение [=](WriteTypeT val) { return this->ConvertValue<uint16_t>(val); }
46     Выходит из ближайшего цикла или switch — break;
47   Ветка DT_INT16
48     Записывает в convert_value_func_ значение [=](WriteTypeT val) { return this->ConvertValue<int16_t>(val); }
51     Выходит из ближайшего цикла или switch — break;
52   Ветка DT_UINT32
53     Записывает в convert_value_func_ значение [=](WriteTypeT val) { return this->ConvertValue<uint32_t>(val); }
56     Выходит из ближайшего цикла или switch — break;
57   Ветка DT_INT32
58     Записывает в convert_value_func_ значение [=](WriteTypeT val) { return this->ConvertValue<int32_t>(val); }
61     Выходит из ближайшего цикла или switch — break;
62   Ветка DT_FLOAT32
63     Записывает в convert_value_func_ значение [=](WriteTypeT val) { return this->ConvertValue<float>(val); }
66     Выходит из ближайшего цикла или switch — break;
67   Ветка DT_FLOAT64
68     Записывает в convert_value_func_ значение [=](WriteTypeT val) { return this->ConvertValue<double>(val); }
71     Выходит из ближайшего цикла или switch — break;
72   Ветка default
73     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-422212"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0102

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 33 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0102(WriteTypeT val)
```

Лямбда AST · строки 33–35

```
33 Захват лямбды — [=]
34 Возвращает this->ConvertValue<uint8_t>(val)
```

<a id="sym-422213"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0202

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 38 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0202(WriteTypeT val)
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — [=]
39 Возвращает this->ConvertValue<int8_t>(val)
```

<a id="sym-422214"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0302

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 43 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0302(WriteTypeT val)
```

Лямбда AST · строки 43–45

```
43 Захват лямбды — [=]
44 Возвращает this->ConvertValue<uint16_t>(val)
```

<a id="sym-422215"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0402

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 48 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0402(WriteTypeT val)
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — [=]
49 Возвращает this->ConvertValue<int16_t>(val)
```

<a id="sym-422216"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0502

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 53 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0502(WriteTypeT val)
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — [=]
54 Возвращает this->ConvertValue<uint32_t>(val)
```

<a id="sym-422217"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0602

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 58 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0602(WriteTypeT val)
```

Лямбда AST · строки 58–60

```
58 Захват лямбды — [=]
59 Возвращает this->ConvertValue<int32_t>(val)
```

<a id="sym-422218"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0702

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 63 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0702(WriteTypeT val)
```

Лямбда AST · строки 63–65

```
63 Захват лямбды — [=]
64 Возвращает this->ConvertValue<float>(val)
```

<a id="sym-422219"></a>

## draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0802

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 68 · function

```
draco::PlyPropertyWriter::PlyPropertyWriter::__anon270710ef0802(WriteTypeT val)
```

Лямбда AST · строки 68–70

```
68 Захват лямбды — [=]
69 Возвращает this->ConvertValue<double>(val)
```

<a id="sym-422220"></a>

## draco::PlyPropertyWriter::PushBackValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 77 · function

```
void draco::PlyPropertyWriter::PushBackValue(WriteTypeT value) const
```

Возвращает результат convert_value_func_ с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает convert_value_func_(value)
```

<a id="sym-422221"></a>

## draco::PlyPropertyWriter::ConvertValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_property_writer.h, строка 83 · function

```
void draco::PlyPropertyWriter::ConvertValue(WriteTypeT value) const
```

AST · строки 83–86

```
84 Объявляет — const SourceTypeT src_val = static_cast<SourceTypeT>(value);
85 Вызывает property_->push_back_value(&src_val)
```

<a id="sym-422222"></a>

## draco::PlyProperty::PlyProperty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 41 · prototype

```
draco::PlyProperty::PlyProperty(const std::string & name,DataType data_type,DataType list_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-422223"></a>

## draco::PlyProperty::ReserveData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 42 · function

```
void draco::PlyProperty::ReserveData(int num_entries)
```

AST · строки 42–44

```
43 Вызывает data_.reserve(DataTypeLength(data_type_) * num_entries)
```

<a id="sym-422224"></a>

## draco::PlyProperty::GetListEntryOffset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 46 · function

```
int64_t draco::PlyProperty::GetListEntryOffset(int entry_id) const
```

AST · строки 46–48

```
47 Возвращает list_data_[entry_id * 2]
```

<a id="sym-422225"></a>

## draco::PlyProperty::GetListEntryNumValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 49 · function

```
int64_t draco::PlyProperty::GetListEntryNumValues(int entry_id) const
```

AST · строки 49–51

```
50 Возвращает list_data_[entry_id * 2 + 1]
```

<a id="sym-422226"></a>

## draco::PlyProperty::GetDataEntryAddress

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 52 · function

```
const void * draco::PlyProperty::GetDataEntryAddress(int entry_id) const
```

AST · строки 52–54

```
53 Возвращает data_.data() + entry_id * data_type_num_bytes_
```

<a id="sym-422227"></a>

## draco::PlyProperty::push_back_value

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 55 · function

```
void draco::PlyProperty::push_back_value(const void * data)
```

AST · строки 55–58

```
56 Вызывает data_.insert(data_.end(), static_cast<const uint8_t *>(data), static_cast<const uint8_t *>(data) + data_type_num_bytes_)
```

<a id="sym-422228"></a>

## draco::PlyProperty::name

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 60 · function

```
const std::string & draco::PlyProperty::name() const
```

Границы Ctags · строки 60–60

```
60 Возвращает name_
```

<a id="sym-422229"></a>

## draco::PlyProperty::is_list

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 61 · function

```
bool draco::PlyProperty::is_list() const
```

Результат определяет оператор != для левого операнда list_data_type_ и правого операнда DT_INVALID.

AST · строки 61–61

```
61 Возвращает list_data_type_ != DT_INVALID
```

<a id="sym-422230"></a>

## draco::PlyProperty::data_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 62 · function

```
DataType draco::PlyProperty::data_type() const
```

AST · строки 62–62

```
62 Возвращает data_type_
```

<a id="sym-422231"></a>

## draco::PlyProperty::data_type_num_bytes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 63 · function

```
int draco::PlyProperty::data_type_num_bytes() const
```

AST · строки 63–63

```
63 Возвращает data_type_num_bytes_
```

<a id="sym-422232"></a>

## draco::PlyProperty::list_data_type

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 64 · function

```
DataType draco::PlyProperty::list_data_type() const
```

AST · строки 64–64

```
64 Возвращает list_data_type_
```

<a id="sym-422233"></a>

## draco::PlyProperty::list_data_type_num_bytes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 65 · function

```
int draco::PlyProperty::list_data_type_num_bytes() const
```

AST · строки 65–65

```
65 Возвращает list_data_type_num_bytes_
```

<a id="sym-422234"></a>

## draco::PlyElement::PlyElement

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 82 · prototype

```
draco::PlyElement::PlyElement(const std::string & name,int64_t num_entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-422235"></a>

## draco::PlyElement::AddProperty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 83 · function

```
void draco::PlyElement::AddProperty(const PlyProperty & prop)
```

AST · строки 83–89

```
84 Записывает в property_index_[prop.name()] значение static_cast<int>(properties_.size())
85 Вызывает properties_.emplace_back(prop)
86 Если (!properties_.back().is_list())
87   Вызывает properties_.back().ReserveData(static_cast<int>(num_entries_))
```

<a id="sym-422236"></a>

## draco::PlyElement::GetPropertyByName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 91 · function

```
const PlyProperty * draco::PlyElement::GetPropertyByName(const std::string & name) const
```

AST · строки 91–97

```
92 Объявляет — const auto it = property_index_.find(name);
93 Если (it != property_index_.end())
94   Возвращает &properties_[it->second]
96 Возвращает nullptr
```

<a id="sym-422237"></a>

## draco::PlyElement::num_properties

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 99 · function

```
int draco::PlyElement::num_properties() const
```

AST · строки 99–99

```
99 Возвращает static_cast<int>(properties_.size())
```

<a id="sym-422238"></a>

## draco::PlyElement::num_entries

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 100 · function

```
int draco::PlyElement::num_entries() const
```

AST · строки 100–100

```
100 Возвращает static_cast<int>(num_entries_)
```

<a id="sym-422239"></a>

## draco::PlyElement::property

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 101 · function

```
const PlyProperty & draco::PlyElement::property(int prop_index) const
```

Возвращает результат индексирования properties_ значением prop_index. Проверка допустимости индекса внутри оператора [] зависит от типа properties_.

Границы Ctags · строки 101–103

```
102 Возвращает properties_[prop_index]
```

<a id="sym-422240"></a>

## draco::PlyElement::property

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 104 · function

```
PlyProperty & draco::PlyElement::property(int prop_index)
```

Возвращает результат индексирования properties_ значением prop_index. Проверка допустимости индекса внутри оператора [] зависит от типа properties_.

Границы Ctags · строки 104–104

```
104 Возвращает properties_[prop_index]
```

<a id="sym-422241"></a>

## draco::PlyReader::PlyReader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 117 · prototype

```
draco::PlyReader::PlyReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-422242"></a>

## draco::PlyReader::Read

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 118 · prototype

```
Status draco::PlyReader::Read(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422243"></a>

## draco::PlyReader::GetElementByName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 120 · function

```
const PlyElement * draco::PlyReader::GetElementByName(const std::string & name) const
```

AST · строки 120–126

```
121 Объявляет — const auto it = element_index_.find(name);
122 Если (it != element_index_.end())
123   Возвращает &elements_[it->second]
125 Возвращает nullptr
```

<a id="sym-422244"></a>

## draco::PlyReader::num_elements

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 128 · function

```
int draco::PlyReader::num_elements() const
```

AST · строки 128–128

```
128 Возвращает static_cast<int>(elements_.size())
```

<a id="sym-422245"></a>

## draco::PlyReader::element

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 129 · function

```
const PlyElement & draco::PlyReader::element(int element_index) const
```

Возвращает результат индексирования elements_ значением element_index. Проверка допустимости индекса внутри оператора [] зависит от типа elements_.

Границы Ctags · строки 129–131

```
130 Возвращает elements_[element_index]
```

<a id="sym-422246"></a>

## draco::PlyReader::ParseHeader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 136 · prototype

```
Status draco::PlyReader::ParseHeader(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422247"></a>

## draco::PlyReader::ParseEndHeader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 137 · prototype

```
StatusOr<bool> draco::PlyReader::ParseEndHeader(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422248"></a>

## draco::PlyReader::ParseElement

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 138 · prototype

```
bool draco::PlyReader::ParseElement(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422249"></a>

## draco::PlyReader::ParseProperty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 139 · prototype

```
StatusOr<bool> draco::PlyReader::ParseProperty(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422250"></a>

## draco::PlyReader::ParsePropertiesData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 140 · prototype

```
bool draco::PlyReader::ParsePropertiesData(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422251"></a>

## draco::PlyReader::ParseElementData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 141 · prototype

```
bool draco::PlyReader::ParseElementData(DecoderBuffer * buffer,int element_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422252"></a>

## draco::PlyReader::ParseElementDataAscii

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 142 · prototype

```
bool draco::PlyReader::ParseElementDataAscii(DecoderBuffer * buffer,int element_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422253"></a>

## draco::PlyReader::SplitWords

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 145 · prototype

```
std::vector<std::string> draco::PlyReader::SplitWords(const std::string & line)
```

Комментарий исходника

```
Splits |line| by whitespace characters.
```

<a id="sym-422254"></a>

## draco::PlyReader::GetDataTypeFromString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/ply_reader.h, строка 146 · prototype

```
DataType draco::PlyReader::GetDataTypeFromString(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422255"></a>

## draco::WritePointCloudIntoStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/point_cloud_io.h, строка 25 · function

```
OutStreamT draco::WritePointCloudIntoStream(const PointCloud * pc,OutStreamT && os,PointCloudEncodingMethod method,const EncoderOptions & options)
```

AST · строки 25–41

```
28 Объявляет — EncoderBuffer buffer;
29 Объявляет — EncoderOptions local_options = options;
30 Объявляет — ExpertEncoder encoder(*pc);
31 Вызывает encoder.Reset(local_options)
32 Вызывает encoder.SetEncodingMethod(method)
33 Если (!encoder.EncodeToBuffer(&buffer).ok())
34   Вызывает os.setstate(std::ios_base::badbit)
35   Возвращает os
38 Вызывает os.write(static_cast<const char *>(buffer.data()), buffer.size())
40 Возвращает os
```

<a id="sym-422256"></a>

## draco::WritePointCloudIntoStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/point_cloud_io.h, строка 44 · function

```
OutStreamT draco::WritePointCloudIntoStream(const PointCloud * pc,OutStreamT && os,PointCloudEncodingMethod method)
```

AST · строки 44–48

```
46 Объявляет — const EncoderOptions options = EncoderOptions::CreateDefaultOptions();
47 Возвращает WritePointCloudIntoStream(pc, os, method, options)
```

<a id="sym-422257"></a>

## draco::WritePointCloudIntoStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/point_cloud_io.h, строка 51 · function

```
OutStreamT & draco::WritePointCloudIntoStream(const PointCloud * pc,OutStreamT && os)
```

Возвращает результат WritePointCloudIntoStream с аргументами pc, os, POINT_CLOUD_SEQUENTIAL_ENCODING. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–53

```
52 Возвращает WritePointCloudIntoStream(pc, os, POINT_CLOUD_SEQUENTIAL_ENCODING)
```

<a id="sym-422258"></a>

## draco::ReadPointCloudFromStream

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/point_cloud_io.h, строка 56 · function

```
InStreamT & draco::ReadPointCloudFromStream(std::unique_ptr<PointCloud> * point_cloud,InStreamT && is)
```

Границы Ctags · строки 56–77

```
59 Объявляет — const auto start_pos = is.tellg();
60 Вызывает is.seekg(0, std::ios::end)
61 Объявляет — const std::streampos is_size = is.tellg() - start_pos;
62 Вызывает is.seekg(start_pos)
63 Объявляет — std::vector<char> data(is_size);
64 Вызывает is.read(&data[0], is_size)
67 Объявляет — DecoderBuffer buffer;
68 Вызывает buffer.Init(&data[0], data.size())
69 Объявляет — Decoder decoder;
70 Объявляет — auto statusor = decoder.DecodePointCloudFromBuffer(&buffer);
71 Записывает в *point_cloud значение std::move(statusor).value()
72 Если (!statusor.ok() || *point_cloud == nullptr)
73   Вызывает is.setstate(std::ios_base::badbit)
76 Возвращает is
```

<a id="sym-422259"></a>

## draco::ReadPointCloudFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/point_cloud_io.h, строка 84 · prototype

```
StatusOr<std::unique_ptr<PointCloud>> draco::ReadPointCloudFromFile(const std::string & file_name)
```

Комментарий исходника

```
Reads a point cloud from a file. The function automatically chooses the
correct decoder based on the extension of the files. Currently, .obj and .ply
files are supported. Other file extensions are processed by the default
draco::PointCloudDecoder.
Returns nullptr with an error status if the decoding failed.
```

<a id="sym-422260"></a>

## draco::ReadSceneFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/scene_io.h, строка 33 · prototype

```
StatusOr<std::unique_ptr<Scene>> draco::ReadSceneFromFile(const std::string & file_name)
```

Употребления имени в той же области · [строка 84](symbols-0422.md#sym-421794)

Комментарий исходника

```
Reads a scene from a file. Currently only GLTF 2.0 scene files are supported.
The second form returns the files associated with the scene via the
|scene_files| argument.
```

<a id="sym-422261"></a>

## draco::ReadSceneFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/scene_io.h, строка 35 · prototype

```
StatusOr<std::unique_ptr<Scene>> draco::ReadSceneFromFile(const std::string & file_name,std::vector<std::string> * scene_files)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-0422.md#sym-421794)

<a id="sym-422262"></a>

## draco::WriteSceneToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/scene_io.h, строка 39 · prototype

```
Status draco::WriteSceneToFile(const std::string & file_name,const Scene & scene)
```

Комментарий исходника

```
Writes a scene into a file.
```

<a id="sym-422263"></a>

## draco::WriteSceneToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/scene_io.h, строка 49 · prototype

```
Status draco::WriteSceneToFile(const std::string & file_name,const Scene & scene,const Options & options)
```

Комментарий исходника

```
Writes a scene into a file, configurable with |options|.

Supported options:

force_usd_vertex_interpolation=<bool> - forces implicit vertex
interpolation while exporting to USD
(default = false)
```

<a id="sym-422264"></a>

## draco::StdioFileReader::Open

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 19 · prototype

```
std::unique_ptr<FileReaderInterface> draco::StdioFileReader::Open(const std::string & file_name)
```

Комментарий исходника

```
Creates and returns a StdioFileReader that reads from |file_name|.
Returns nullptr when the file does not exist or cannot be read.
```

<a id="sym-422265"></a>

## draco::StdioFileReader::StdioFileReader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 22 · prototype

```
draco::StdioFileReader::StdioFileReader()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-422266"></a>

## draco::StdioFileReader::StdioFileReader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 23 · prototype

```
draco::StdioFileReader::StdioFileReader(const StdioFileReader &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-422267"></a>

## draco::StdioFileReader::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 24 · prototype

```
StdioFileReader & draco::StdioFileReader::operator =(const StdioFileReader &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-422268"></a>

## draco::StdioFileReader::StdioFileReader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 26 · prototype

```
draco::StdioFileReader::StdioFileReader(StdioFileReader &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-422269"></a>

## draco::StdioFileReader::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 27 · prototype

```
StdioFileReader & draco::StdioFileReader::operator =(StdioFileReader &&)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-422270"></a>

## draco::StdioFileReader::ReadFileToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 33 · prototype

```
bool draco::StdioFileReader::ReadFileToBuffer(std::vector<char> * buffer)
```

Комментарий исходника

```
Reads the entire contents of the input file into |buffer| and returns true.
```

<a id="sym-422271"></a>

## draco::StdioFileReader::ReadFileToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 34 · prototype

```
bool draco::StdioFileReader::ReadFileToBuffer(std::vector<uint8_t> * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422272"></a>

## draco::StdioFileReader::GetFileSize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 37 · prototype

```
size_t draco::StdioFileReader::GetFileSize()
```

Комментарий исходника

```
Returns the size of the file.
```

<a id="sym-422273"></a>

## draco::StdioFileReader::StdioFileReader

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_reader.h, строка 40 · function

```
draco::StdioFileReader::StdioFileReader(FILE * file)
```

AST · строки 40–40

```
40 Инициализирует — : file_(file)
40 Пустое тело функции.
```

<a id="sym-422274"></a>

## draco::StdioFileWriter::Open

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_writer.h, строка 17 · prototype

```
std::unique_ptr<FileWriterInterface> draco::StdioFileWriter::Open(const std::string & file_name)
```

Комментарий исходника

```
Creates and returns a StdioFileWriter that writes to |file_name|.
Returns nullptr when |file_name| cannot be opened for writing.
```

<a id="sym-422275"></a>

## draco::StdioFileWriter::StdioFileWriter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_writer.h, строка 20 · prototype

```
draco::StdioFileWriter::StdioFileWriter()
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-422276"></a>

## draco::StdioFileWriter::StdioFileWriter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_writer.h, строка 21 · prototype

```
draco::StdioFileWriter::StdioFileWriter(const StdioFileWriter &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-422277"></a>

## draco::StdioFileWriter::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_writer.h, строка 22 · prototype

```
StdioFileWriter & draco::StdioFileWriter::operator =(const StdioFileWriter &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-422278"></a>

## draco::StdioFileWriter::StdioFileWriter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_writer.h, строка 24 · prototype

```
draco::StdioFileWriter::StdioFileWriter(StdioFileWriter &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-422279"></a>

## draco::StdioFileWriter::operator =

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_writer.h, строка 25 · prototype

```
StdioFileWriter & draco::StdioFileWriter::operator =(StdioFileWriter &&)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-422280"></a>

## draco::StdioFileWriter::Write

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_writer.h, строка 31 · prototype

```
bool draco::StdioFileWriter::Write(const char * buffer,size_t size)
```

Комментарий исходника

```
Writes |size| bytes to |file_| from |buffer|. Returns true for success.
```

<a id="sym-422281"></a>

## draco::StdioFileWriter::StdioFileWriter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stdio_file_writer.h, строка 34 · function

```
draco::StdioFileWriter::StdioFileWriter(FILE * file)
```

AST · строки 34–34

```
34 Инициализирует — : file_(file)
34 Пустое тело функции.
```

<a id="sym-422282"></a>

## draco::StlDecoder::DecodeFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stl_decoder.h, строка 32 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::StlDecoder::DecodeFromFile(const std::string & file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-422283"></a>

## draco::StlDecoder::DecodeFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stl_decoder.h, строка 33 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::StlDecoder::DecodeFromBuffer(DecoderBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-422284"></a>

## draco::StlEncoder::StlEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stl_encoder.h, строка 29 · prototype

```
draco::StlEncoder::StlEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-422285"></a>

## draco::StlEncoder::EncodeToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stl_encoder.h, строка 34 · prototype

```
Status draco::StlEncoder::EncodeToFile(const Mesh & mesh,const std::string & file_name)
```

Комментарий исходника

```
Encodes the mesh and saves it into a file.
Returns false when either the encoding failed or when the file couldn't be
opened.
```

<a id="sym-422286"></a>

## draco::StlEncoder::EncodeToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stl_encoder.h, строка 37 · prototype

```
Status draco::StlEncoder::EncodeToBuffer(const Mesh & mesh,EncoderBuffer * out_buffer)
```

Комментарий исходника

```
Encodes the mesh into a buffer.
```

<a id="sym-422287"></a>

## draco::StlEncoder::EncodeInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stl_encoder.h, строка 40 · prototype

```
Status draco::StlEncoder::EncodeInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-422288"></a>

## draco::StlEncoder::buffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/stl_encoder.h, строка 41 · function

```
EncoderBuffer * draco::StlEncoder::buffer() const
```

AST · строки 41–41

```
41 Возвращает out_buffer_
```

<a id="sym-422289"></a>

## draco::ReadTextureFromFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/texture_io.h, строка 31 · prototype

```
StatusOr<std::unique_ptr<Texture>> draco::ReadTextureFromFile(const std::string & file_name)
```

Комментарий исходника

```
Reads a texture from a file. Reads PNG, JPEG and WEBP texture files.
Returns nullptr with an error status if the decoding failed.
```

<a id="sym-422290"></a>

## draco::ReadTextureFromBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/texture_io.h, строка 39 · prototype

```
StatusOr<std::unique_ptr<Texture>> draco::ReadTextureFromBuffer(const uint8_t * buffer,size_t buffer_size,const std::string & mime_type)
```

Комментарий исходника

```
Same as ReadTextureFromFile() but the texture data is parsed from a |buffer|.
|mime_type| should be set to a type of the texture encoded in |buffer|.
Supported mime types are "image/jpeg", "image/png" and "image/webp".
TODO(ostava): We should be able to get the mime type directly from the
|buffer| but our image decoding library doesn't support this at this time.
```

<a id="sym-422291"></a>

## draco::WriteTextureToFile

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/texture_io.h, строка 47 · prototype

```
Status draco::WriteTextureToFile(const std::string & file_name,const Texture & texture)
```

Комментарий исходника

```
Writes a texture into a file. Can write PNG, JPEG, WEBP, and KTX2 (with Basis
compression) texture files depending on the extension specified in
|file_name| and image format specified in |texture|. Note that images with
Basis compression can only be saved to files in KTX2 format and not to files
with "basis" extension. Returns an error status if the writing failed.
```

<a id="sym-422292"></a>

## draco::WriteTextureToBuffer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/texture_io.h, строка 50 · prototype

```
Status draco::WriteTextureToBuffer(const Texture & texture,std::vector<uint8_t> * buffer)
```

Комментарий исходника

```
Writes a |texture| into |buffer|.
```

<a id="sym-422293"></a>

## draco::TinyGltfUtils::TinyGltfUtils

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 34 · function

```
draco::TinyGltfUtils::TinyGltfUtils()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-422294"></a>

## draco::TinyGltfUtils::GetNumComponentsForType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 37 · prototype

```
int draco::TinyGltfUtils::GetNumComponentsForType(int type)
```

Комментарий исходника

```
Returns the number of components for the attribute type.
```

<a id="sym-422295"></a>

## draco::TinyGltfUtils::TextToMaterialMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 40 · prototype

```
Material::TransparencyMode draco::TinyGltfUtils::TextToMaterialMode(const std::string & mode)
```

Комментарий исходника

```
Returns the material transparency mode in |mode|.
```

<a id="sym-422296"></a>

## draco::TinyGltfUtils::TextToSamplerInterpolation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 43 · prototype

```
AnimationSampler::SamplerInterpolation draco::TinyGltfUtils::TextToSamplerInterpolation(const std::string & interpolation)
```

Комментарий исходника

```
Returns the animation sampler interpolation in |interpolation|.
```

<a id="sym-422297"></a>

## draco::TinyGltfUtils::TextToChannelTransformation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 47 · prototype

```
AnimationChannel::ChannelTransformation draco::TinyGltfUtils::TextToChannelTransformation(const std::string & path)
```

Комментарий исходника

```
Returns the animation channel transformation in |path|.
```

<a id="sym-422298"></a>

## draco::TinyGltfUtils::AddChannelToAnimation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 54 · prototype

```
Status draco::TinyGltfUtils::AddChannelToAnimation(const tinygltf::Model & model,const tinygltf::Animation & input_animation,const tinygltf::AnimationChannel & channel,int node_index,Animation * animation)
```

Комментарий исходника

```
Adds all of the animation data associated with a channel.
The channel references a sampler, whose data will be added to the
|animation|. The sampler references input and output accessors,
whose data will be added to the |animation|.
```

<a id="sym-422299"></a>

## draco::TinyGltfUtils::AddSamplerToAnimation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 61 · prototype

```
Status draco::TinyGltfUtils::AddSamplerToAnimation(const tinygltf::Model & model,const tinygltf::AnimationSampler & sampler,Animation * animation)
```

Комментарий исходника

```
Adds all of the sampler data. The sampler references
input and output accessors, whose data will be added to the |animation|.
```

<a id="sym-422300"></a>

## draco::TinyGltfUtils::AddAccessorToAnimationData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 67 · prototype

```
Status draco::TinyGltfUtils::AddAccessorToAnimationData(const tinygltf::Model & model,const tinygltf::Accessor & accessor,NodeAnimationData * node_animation_data)
```

Комментарий исходника

```
Converts the gltf2 animation accessor and adds it to
|node_animation_data|.
```

<a id="sym-422301"></a>

## draco::TinyGltfUtils::CopyDataAsFloat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 73 · function

```
StatusOr<std::vector<T>> draco::TinyGltfUtils::CopyDataAsFloat(const tinygltf::Model & model,const tinygltf::Accessor & accessor)
```

AST · строки 73–81

```
75 Объявляет — const int num_components = GetNumComponentsForType(accessor.type);
76 Если (num_components != T::dimension)
77   Возвращает Status(Status::DRACO_ERROR, "Dimension does not equal num components.")
80 Возвращает CopyDataAsFloatImpl<T>(model, accessor)
```

<a id="sym-422302"></a>

## draco::TinyGltfUtils::CopyDataAsFloatImpl

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 85 · function

```
StatusOr<std::vector<T>> draco::TinyGltfUtils::CopyDataAsFloatImpl(const tinygltf::Model & model,const tinygltf::Accessor & accessor)
```

AST · строки 85–129

```
87 Если (accessor.componentType != TINYGLTF_COMPONENT_TYPE_FLOAT)
88   Возвращает Status(Status::DRACO_ERROR, "Non-float data is not supported by CopyDataAsFloat().")
91 Если (accessor.bufferView < 0)
92   Возвращает Status(Status::DRACO_ERROR, "Error CopyDataAsFloat() bufferView < 0.")
96 Объявляет — const tinygltf::BufferView &buffer_view = model.bufferViews[accessor.bufferView];
98 Если (buffer_view.buffer < 0)
99   Возвращает Status(Status::DRACO_ERROR, "Error CopyDataAsFloat() buffer < 0.")
102 Объявляет — const tinygltf::Buffer &buffer = model.buffers[buffer_view.buffer];
104 Объявляет — const unsigned char *const data_start = buffer.data.data() + buffer_view.byteOffset + accessor.byteOffset;
106 Объявляет — const int byte_stride = accessor.ByteStride(buffer_view);
107 Объявляет — const int component_size = tinygltf::GetComponentSizeInBytes(accessor.componentType);
110 Объявляет — std::vector<T> output;
111 Вызывает output.resize(accessor.count)
113 Объявляет — const int num_components = GetNumComponentsForType(accessor.type);
114 Объявляет — const unsigned char *data = data_start;
115 Цикл — for (int i = 0; i < accessor.count; ++i)
116   Объявляет — T values;
118   Цикл — for (int c = 0; c < num_components; ++c)
119     Объявляет — float value = 0.0f;
120     Вызывает memcpy(&value, data + (c * component_size), component_size)
121     Вызывает SetDataImpl<T>(value, c, &values)
124   Записывает в output[i] значение values
125   Обновляет data операцией += с byte_stride
128 Возвращает output
```

<a id="sym-422303"></a>

## draco::TinyGltfUtils::SetDataImpl

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/io/tiny_gltf_utils.h, строка 132 · function

```
void draco::TinyGltfUtils::SetDataImpl(float value,int index,T * values)
```

AST · строки 132–134

```
133 Записывает в (*values)[index] значение value
```

<a id="sym-422304"></a>

## draco::Material::Material

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 42 · prototype

```
draco::Material::Material()
```

Реализация для этой записи пока не установлена.

<a id="sym-422305"></a>

## draco::Material::Material

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 43 · prototype

```
draco::Material::Material(TextureLibrary * texture_library)
```

Реализация для этой записи пока не установлена.

<a id="sym-422306"></a>

## draco::Material::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 46 · prototype

```
void draco::Material::Copy(const Material & src)
```

Комментарий исходника

```
Copies all material data from the |src| material to this material.
```

<a id="sym-422307"></a>

## draco::Material::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 50 · prototype

```
void draco::Material::Clear()
```

Комментарий исходника

```
Deletes all texture maps and resets all material properties to default
values.
```

<a id="sym-422308"></a>

## draco::Material::ClearTextureMaps

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 54 · prototype

```
void draco::Material::ClearTextureMaps()
```

Комментарий исходника

```
Deletes all texture maps from the material while keeping other material
properties unchanged.
```

<a id="sym-422309"></a>

## draco::Material::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 56 · function

```
const std::string & draco::Material::GetName() const
```

Границы Ctags · строки 56–56

```
56 Возвращает name_
```

<a id="sym-422310"></a>

## draco::Material::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 57 · function

```
void draco::Material::SetName(const std::string & name)
```

Выполняет присваивание name_ из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в name_ значение name
```

<a id="sym-422311"></a>

## draco::Material::GetColorFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 58 · function

```
Vector4f draco::Material::GetColorFactor() const
```

AST · строки 58–58

```
58 Возвращает color_factor_
```

<a id="sym-422312"></a>

## draco::Material::SetColorFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 59 · function

```
void draco::Material::SetColorFactor(const Vector4f & color_factor)
```

Выполняет присваивание color_factor_ из color_factor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–61

```
60 Записывает в color_factor_ значение color_factor
```

<a id="sym-422313"></a>

## draco::Material::GetMetallicFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 62 · function

```
float draco::Material::GetMetallicFactor() const
```

AST · строки 62–62

```
62 Возвращает metallic_factor_
```

<a id="sym-422314"></a>

## draco::Material::SetMetallicFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 63 · function

```
void draco::Material::SetMetallicFactor(float metallic_factor)
```

Выполняет присваивание metallic_factor_ из metallic_factor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–65

```
64 Записывает в metallic_factor_ значение metallic_factor
```

<a id="sym-422315"></a>

## draco::Material::GetRoughnessFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 66 · function

```
float draco::Material::GetRoughnessFactor() const
```

AST · строки 66–66

```
66 Возвращает roughness_factor_
```

<a id="sym-422316"></a>

## draco::Material::SetRoughnessFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 67 · function

```
void draco::Material::SetRoughnessFactor(float roughness_factor)
```

Выполняет присваивание roughness_factor_ из roughness_factor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–69

```
68 Записывает в roughness_factor_ значение roughness_factor
```

<a id="sym-422317"></a>

## draco::Material::GetEmissiveFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 70 · function

```
Vector3f draco::Material::GetEmissiveFactor() const
```

AST · строки 70–70

```
70 Возвращает emissive_factor_
```

<a id="sym-422318"></a>

## draco::Material::SetEmissiveFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 71 · function

```
void draco::Material::SetEmissiveFactor(const Vector3f & emissive_factor)
```

Выполняет присваивание emissive_factor_ из emissive_factor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–73

```
72 Записывает в emissive_factor_ значение emissive_factor
```

<a id="sym-422319"></a>

## draco::Material::GetDoubleSided

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 74 · function

```
bool draco::Material::GetDoubleSided() const
```

AST · строки 74–74

```
74 Возвращает double_sided_
```

<a id="sym-422320"></a>

## draco::Material::SetDoubleSided

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 75 · function

```
void draco::Material::SetDoubleSided(bool double_sided)
```

Выполняет присваивание double_sided_ из double_sided. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в double_sided_ значение double_sided
```

<a id="sym-422321"></a>

## draco::Material::GetTransparencyMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 76 · function

```
TransparencyMode draco::Material::GetTransparencyMode() const
```

AST · строки 76–76

```
76 Возвращает transparency_mode_
```

<a id="sym-422322"></a>

## draco::Material::SetTransparencyMode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 77 · function

```
void draco::Material::SetTransparencyMode(TransparencyMode mode)
```

Выполняет присваивание transparency_mode_ из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в transparency_mode_ значение mode
```

<a id="sym-422323"></a>

## draco::Material::GetAlphaCutoff

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 78 · function

```
float draco::Material::GetAlphaCutoff() const
```

AST · строки 78–78

```
78 Возвращает alpha_cutoff_
```

<a id="sym-422324"></a>

## draco::Material::SetAlphaCutoff

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 79 · function

```
void draco::Material::SetAlphaCutoff(float alpha_cutoff)
```

Выполняет присваивание alpha_cutoff_ из alpha_cutoff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в alpha_cutoff_ значение alpha_cutoff
```

<a id="sym-422325"></a>

## draco::Material::GetNormalTextureScale

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 80 · function

```
float draco::Material::GetNormalTextureScale() const
```

AST · строки 80–80

```
80 Возвращает normal_texture_scale_
```

<a id="sym-422326"></a>

## draco::Material::SetNormalTextureScale

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 81 · function

```
void draco::Material::SetNormalTextureScale(float scale)
```

Выполняет присваивание normal_texture_scale_ из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в normal_texture_scale_ значение scale
```

<a id="sym-422327"></a>

## draco::Material::GetUnlit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 84 · function

```
bool draco::Material::GetUnlit() const
```

AST · строки 84–84

```
84 Возвращает unlit_
```

<a id="sym-422328"></a>

## draco::Material::SetUnlit

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 85 · function

```
void draco::Material::SetUnlit(bool unlit)
```

Выполняет присваивание unlit_ из unlit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в unlit_ значение unlit
```

<a id="sym-422329"></a>

## draco::Material::HasSheen

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 88 · function

```
bool draco::Material::HasSheen() const
```

AST · строки 88–88

```
88 Возвращает has_sheen_
```

<a id="sym-422330"></a>

## draco::Material::SetHasSheen

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 89 · function

```
void draco::Material::SetHasSheen(bool value)
```

Выполняет присваивание has_sheen_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в has_sheen_ значение value
```

<a id="sym-422331"></a>

## draco::Material::GetSheenColorFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 90 · function

```
Vector3f draco::Material::GetSheenColorFactor() const
```

AST · строки 90–90

```
90 Возвращает sheen_color_factor_
```

<a id="sym-422332"></a>

## draco::Material::SetSheenColorFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 91 · function

```
void draco::Material::SetSheenColorFactor(const Vector3f & value)
```

Выполняет присваивание sheen_color_factor_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–93

```
92 Записывает в sheen_color_factor_ значение value
```

<a id="sym-422333"></a>

## draco::Material::GetSheenRoughnessFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 94 · function

```
float draco::Material::GetSheenRoughnessFactor() const
```

AST · строки 94–94

```
94 Возвращает sheen_roughness_factor_
```

<a id="sym-422334"></a>

## draco::Material::SetSheenRoughnessFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 95 · function

```
void draco::Material::SetSheenRoughnessFactor(float value)
```

Выполняет присваивание sheen_roughness_factor_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в sheen_roughness_factor_ значение value
```

<a id="sym-422335"></a>

## draco::Material::HasTransmission

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 98 · function

```
bool draco::Material::HasTransmission() const
```

AST · строки 98–98

```
98 Возвращает has_transmission_
```

<a id="sym-422336"></a>

## draco::Material::SetHasTransmission

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 99 · function

```
void draco::Material::SetHasTransmission(bool value)
```

Выполняет присваивание has_transmission_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в has_transmission_ значение value
```

<a id="sym-422337"></a>

## draco::Material::GetTransmissionFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 100 · function

```
float draco::Material::GetTransmissionFactor() const
```

AST · строки 100–100

```
100 Возвращает transmission_factor_
```

<a id="sym-422338"></a>

## draco::Material::SetTransmissionFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 101 · function

```
void draco::Material::SetTransmissionFactor(float value)
```

Выполняет присваивание transmission_factor_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в transmission_factor_ значение value
```

<a id="sym-422339"></a>

## draco::Material::HasClearcoat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 104 · function

```
bool draco::Material::HasClearcoat() const
```

AST · строки 104–104

```
104 Возвращает has_clearcoat_
```

<a id="sym-422340"></a>

## draco::Material::SetHasClearcoat

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 105 · function

```
void draco::Material::SetHasClearcoat(bool value)
```

Выполняет присваивание has_clearcoat_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в has_clearcoat_ значение value
```

<a id="sym-422341"></a>

## draco::Material::GetClearcoatFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 106 · function

```
float draco::Material::GetClearcoatFactor() const
```

AST · строки 106–106

```
106 Возвращает clearcoat_factor_
```

<a id="sym-422342"></a>

## draco::Material::SetClearcoatFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 107 · function

```
void draco::Material::SetClearcoatFactor(float value)
```

Выполняет присваивание clearcoat_factor_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в clearcoat_factor_ значение value
```

<a id="sym-422343"></a>

## draco::Material::GetClearcoatRoughnessFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 108 · function

```
float draco::Material::GetClearcoatRoughnessFactor() const
```

AST · строки 108–110

```
109 Возвращает clearcoat_roughness_factor_
```

<a id="sym-422344"></a>

## draco::Material::SetClearcoatRoughnessFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 111 · function

```
void draco::Material::SetClearcoatRoughnessFactor(float value)
```

Выполняет присваивание clearcoat_roughness_factor_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–113

```
112 Записывает в clearcoat_roughness_factor_ значение value
```

<a id="sym-422345"></a>

## draco::Material::HasVolume

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 116 · function

```
bool draco::Material::HasVolume() const
```

AST · строки 116–116

```
116 Возвращает has_volume_
```

<a id="sym-422346"></a>

## draco::Material::SetHasVolume

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 117 · function

```
void draco::Material::SetHasVolume(bool value)
```

Выполняет присваивание has_volume_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в has_volume_ значение value
```

<a id="sym-422347"></a>

## draco::Material::GetThicknessFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 118 · function

```
float draco::Material::GetThicknessFactor() const
```

AST · строки 118–118

```
118 Возвращает thickness_factor_
```

<a id="sym-422348"></a>

## draco::Material::SetThicknessFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 119 · function

```
void draco::Material::SetThicknessFactor(float value)
```

Выполняет присваивание thickness_factor_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в thickness_factor_ значение value
```

<a id="sym-422349"></a>

## draco::Material::GetAttenuationDistance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 120 · function

```
float draco::Material::GetAttenuationDistance() const
```

AST · строки 120–120

```
120 Возвращает attenuation_distance_
```

<a id="sym-422350"></a>

## draco::Material::SetAttenuationDistance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 121 · function

```
void draco::Material::SetAttenuationDistance(float value)
```

Выполняет присваивание attenuation_distance_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в attenuation_distance_ значение value
```

<a id="sym-422351"></a>

## draco::Material::GetAttenuationColor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 122 · function

```
Vector3f draco::Material::GetAttenuationColor() const
```

AST · строки 122–122

```
122 Возвращает attenuation_color_
```

<a id="sym-422352"></a>

## draco::Material::SetAttenuationColor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 123 · function

```
void draco::Material::SetAttenuationColor(const Vector3f & value)
```

Выполняет присваивание attenuation_color_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–125

```
124 Записывает в attenuation_color_ значение value
```

<a id="sym-422353"></a>

## draco::Material::HasIor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 128 · function

```
bool draco::Material::HasIor() const
```

AST · строки 128–128

```
128 Возвращает has_ior_
```

<a id="sym-422354"></a>

## draco::Material::SetHasIor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 129 · function

```
void draco::Material::SetHasIor(bool value)
```

Выполняет присваивание has_ior_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в has_ior_ значение value
```

<a id="sym-422355"></a>

## draco::Material::GetIor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 130 · function

```
float draco::Material::GetIor() const
```

AST · строки 130–130

```
130 Возвращает ior_
```

<a id="sym-422356"></a>

## draco::Material::SetIor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 131 · function

```
void draco::Material::SetIor(float value)
```

Выполняет присваивание ior_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в ior_ значение value
```

<a id="sym-422357"></a>

## draco::Material::HasSpecular

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 134 · function

```
bool draco::Material::HasSpecular() const
```

AST · строки 134–134

```
134 Возвращает has_specular_
```

<a id="sym-422358"></a>

## draco::Material::SetHasSpecular

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 135 · function

```
void draco::Material::SetHasSpecular(bool value)
```

Выполняет присваивание has_specular_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в has_specular_ значение value
```

<a id="sym-422359"></a>

## draco::Material::GetSpecularFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 136 · function

```
float draco::Material::GetSpecularFactor() const
```

AST · строки 136–136

```
136 Возвращает specular_factor_
```

<a id="sym-422360"></a>

## draco::Material::SetSpecularFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 137 · function

```
void draco::Material::SetSpecularFactor(float value)
```

Выполняет присваивание specular_factor_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в specular_factor_ значение value
```

<a id="sym-422361"></a>

## draco::Material::GetSpecularColorFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 138 · function

```
Vector3f draco::Material::GetSpecularColorFactor() const
```

AST · строки 138–138

```
138 Возвращает specular_color_factor_
```

<a id="sym-422362"></a>

## draco::Material::SetSpecularColorFactor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 139 · function

```
void draco::Material::SetSpecularColorFactor(const Vector3f & value)
```

Выполняет присваивание specular_color_factor_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–141

```
140 Записывает в specular_color_factor_ значение value
```

<a id="sym-422363"></a>

## draco::Material::NumTextureMaps

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 144 · function

```
size_t draco::Material::NumTextureMaps() const
```

Возвращает результат texture_maps_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает texture_maps_.size()
```

<a id="sym-422364"></a>

## draco::Material::GetTextureMapByIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 145 · function

```
const TextureMap * draco::Material::GetTextureMapByIndex(int index) const
```

AST · строки 145–147

```
146 Возвращает texture_maps_[index].get()
```

<a id="sym-422365"></a>

## draco::Material::GetTextureMapByIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 148 · function

```
TextureMap * draco::Material::GetTextureMapByIndex(int index)
```

AST · строки 148–150

```
149 Возвращает texture_maps_[index].get()
```

<a id="sym-422366"></a>

## draco::Material::GetTextureMapByType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 151 · function

```
const TextureMap * draco::Material::GetTextureMapByType(TextureMap::Type texture_type) const
```

AST · строки 151–157

```
152 Объявляет — const auto it = texture_map_type_to_index_map_.find(texture_type);
153 Если (it == texture_map_type_to_index_map_.end())
154   Возвращает nullptr
156 Возвращает GetTextureMapByIndex(it->second)
```

<a id="sym-422367"></a>

## draco::Material::GetTextureMapByType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 158 · function

```
TextureMap * draco::Material::GetTextureMapByType(TextureMap::Type texture_type)
```

AST · строки 158–164

```
159 Объявляет — const auto it = texture_map_type_to_index_map_.find(texture_type);
160 Если (it == texture_map_type_to_index_map_.end())
161   Возвращает nullptr
163 Возвращает GetTextureMapByIndex(it->second)
```

<a id="sym-422368"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 171 · prototype

```
void draco::Material::SetTextureMap(std::unique_ptr<Texture> texture,TextureMap::Type texture_map_type,int tex_coord_index)
```

Комментарий исходника

```
TODO(b/146061359): Refactor the set texture map code.
Specifies a new texture map using a texture with a given type.
|tex_coord_index| defines which texture coordinate attribute should be used
to map the texture on the underlying geometry (e.g. tex_coord_index 0 would
use the first texture coordinate attribute).
```

<a id="sym-422369"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 173 · prototype

```
void draco::Material::SetTextureMap(std::unique_ptr<Texture> texture,TextureMap::Type texture_map_type,TextureMap::WrappingMode wrapping_mode,int tex_coord_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422370"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 183 · prototype

```
Status draco::Material::SetTextureMap(Texture * texture,TextureMap::Type texture_map_type,int tex_coord_index)
```

Комментарий исходника

```
Sets a new texture map using a |texture| that is already owned by this
material (that is by one of its texture maps or by the unerlying
|texture_library_|). |transform| is the texture map's transform if set.
|min_filter| and |mag_filter| are the texture filter types. Returns error
status if provided |texture| is not owned by the material.
```

<a id="sym-422371"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 185 · prototype

```
Status draco::Material::SetTextureMap(Texture * texture,TextureMap::Type texture_map_type,TextureMap::WrappingMode wrapping_mode,int tex_coord_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422372"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 188 · prototype

```
Status draco::Material::SetTextureMap(Texture * texture,TextureMap::Type texture_map_type,TextureMap::WrappingMode wrapping_mode,TextureMap::FilterType min_filter,TextureMap::FilterType mag_filter,int tex_coord_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422373"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 192 · prototype

```
Status draco::Material::SetTextureMap(Texture * texture,TextureMap::Type texture_map_type,TextureMap::WrappingMode wrapping_mode,TextureMap::FilterType min_filter,TextureMap::FilterType mag_filter,const TextureTransform & transform,int tex_coord_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422374"></a>

## draco::Material::RemoveTextureMapByIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 201 · prototype

```
std::unique_ptr<TextureMap> draco::Material::RemoveTextureMapByIndex(int index)
```

Комментарий исходника

```
Removes a texture map from the material based on its index or texture type.
The material releases the ownership of the texture map and returns it as
a unique_ptr to allow the caller to use the texture map for other purposes.
```

<a id="sym-422375"></a>

## draco::Material::RemoveTextureMapByType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 202 · prototype

```
std::unique_ptr<TextureMap> draco::Material::RemoveTextureMapByType(TextureMap::Type texture_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-422376"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 206 · prototype

```
void draco::Material::SetTextureMap(TextureMap && texture_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-422377"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 207 · prototype

```
void draco::Material::SetTextureMap(std::unique_ptr<TextureMap> texture_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-422378"></a>

## draco::Material::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 208 · prototype

```
Status draco::Material::SetTextureMap(std::unique_ptr<TextureMap> texture_map,Texture * texture,TextureMap::Type texture_map_type,TextureMap::WrappingMode wrapping_mode,TextureMap::FilterType min_filter,TextureMap::FilterType mag_filter,int tex_coord_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422379"></a>

## draco::Material::IsTextureOwned

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material.h, строка 215 · prototype

```
bool draco::Material::IsTextureOwned(const Texture & texture)
```

Комментарий исходника

```
Returns true if the |texture| is owned by the material.
```

<a id="sym-422380"></a>

## draco::MaterialLibrary::MaterialLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 34 · prototype

```
draco::MaterialLibrary::MaterialLibrary()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-422381"></a>

## draco::MaterialLibrary::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 37 · prototype

```
void draco::MaterialLibrary::Copy(const MaterialLibrary & src)
```

Комментарий исходника

```
Copies the |src| into this instance.
```

<a id="sym-422382"></a>

## draco::MaterialLibrary::Append

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 41 · prototype

```
void draco::MaterialLibrary::Append(const MaterialLibrary & src)
```

Комментарий исходника

```
Appends materials from the |src| library to this library. All materials
and textures are copied over.
```

<a id="sym-422383"></a>

## draco::MaterialLibrary::Clear

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 44 · prototype

```
void draco::MaterialLibrary::Clear()
```

Комментарий исходника

```
Deletes all materials from the material library.
```

<a id="sym-422384"></a>

## draco::MaterialLibrary::NumMaterials

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 48 · function

```
size_t draco::MaterialLibrary::NumMaterials() const
```

Возвращает результат materials_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает materials_.size()
```

<a id="sym-422385"></a>

## draco::MaterialLibrary::GetMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 51 · function

```
const Material * draco::MaterialLibrary::GetMaterial(int index) const
```

AST · строки 51–56

```
52 Если (index < 0 || index >= materials_.size())
53   Возвращает nullptr
55 Возвращает materials_[index].get()
```

<a id="sym-422386"></a>

## draco::MaterialLibrary::MutableMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 60 · prototype

```
Material * draco::MaterialLibrary::MutableMaterial(int index)
```

Комментарий исходника

```
Returns a mutable pointer to a given material. If the material with the
specified |index| does not exist, it is automatically created.
```

<a id="sym-422387"></a>

## draco::MaterialLibrary::RemoveMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 65 · prototype

```
std::unique_ptr<Material> draco::MaterialLibrary::RemoveMaterial(int index)
```

Комментарий исходника

```
Removes a material with a given index and returns it. Caller can ignore the
returned value, in which case the material will be automatically deleted.
Index of all subsequent materials will be decremented by one.
```

<a id="sym-422388"></a>

## draco::MaterialLibrary::GetTextureLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 67 · function

```
const TextureLibrary & draco::MaterialLibrary::GetTextureLibrary() const
```

Границы Ctags · строки 67–67

```
67 Возвращает texture_library_
```

<a id="sym-422389"></a>

## draco::MaterialLibrary::MutableTextureLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 68 · function

```
TextureLibrary & draco::MaterialLibrary::MutableTextureLibrary()
```

Границы Ctags · строки 68–68

```
68 Возвращает texture_library_
```

<a id="sym-422390"></a>

## draco::MaterialLibrary::RemoveUnusedTextures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 72 · prototype

```
void draco::MaterialLibrary::RemoveUnusedTextures()
```

Комментарий исходника

```
Removes all textures that are not referenced by a TextureMap from the
texture library.
```

<a id="sym-422391"></a>

## draco::MaterialLibrary::ComputeTextureMapToTextureIndexMapping

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 76 · prototype

```
std::map<TextureMap *,int> draco::MaterialLibrary::ComputeTextureMapToTextureIndexMapping(const TextureLibrary & library) const
```

Комментарий исходника

```
Returns a map between each TextureMap object and associated texture index
in the texture |library|.
```

<a id="sym-422392"></a>

## draco::MaterialLibrary::AddMaterialsVariant

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 80 · function

```
int draco::MaterialLibrary::AddMaterialsVariant(const std::string & name)
```

AST · строки 80–83

```
81 Вызывает materials_variants_names_.push_back(name)
82 Возвращает materials_variants_names_.size() - 1
```

<a id="sym-422393"></a>

## draco::MaterialLibrary::NumMaterialsVariants

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 86 · function

```
int draco::MaterialLibrary::NumMaterialsVariants() const
```

Возвращает результат materials_variants_names_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает materials_variants_names_.size()
```

<a id="sym-422394"></a>

## draco::MaterialLibrary::GetMaterialsVariantName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/material/material_library.h, строка 89 · function

```
const std::string & draco::MaterialLibrary::GetMaterialsVariantName(int index) const
```

Возвращает результат индексирования materials_variants_names_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа materials_variants_names_.

Границы Ctags · строки 89–91

```
90 Возвращает materials_variants_names_[index]
```

<a id="sym-422395"></a>

## draco::CornerTable::CornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 58 · prototype

```
draco::CornerTable::CornerTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-422396"></a>

## draco::CornerTable::Create

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 59 · prototype

```
std::unique_ptr<CornerTable> draco::CornerTable::Create(const IndexTypeVector<FaceIndex,FaceType> & faces)
```

Реализация для этой записи пока не установлена.

<a id="sym-422397"></a>

## draco::CornerTable::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 65 · prototype

```
bool draco::CornerTable::Init(const IndexTypeVector<FaceIndex,FaceType> & faces)
```

Комментарий исходника

```
Initializes the CornerTable from provides set of indexed faces.
The input faces can represent a non-manifold topology, in which case the
non-manifold edges and vertices are going to be split.
```

<a id="sym-422398"></a>

## draco::CornerTable::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 68 · prototype

```
bool draco::CornerTable::Reset(int num_faces)
```

Комментарий исходника

```
Resets the corner table to the given number of invalid faces.
```

<a id="sym-422399"></a>

## draco::CornerTable::Reset

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 71 · prototype

```
bool draco::CornerTable::Reset(int num_faces,int num_vertices)
```

Комментарий исходника

```
Resets the corner table to the given number of invalid faces and vertices.
```

<a id="sym-422400"></a>

## draco::CornerTable::num_vertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 73 · function

```
int draco::CornerTable::num_vertices() const
```

AST · строки 73–75

```
74 Возвращает static_cast<int>(vertex_corners_.size())
```

<a id="sym-422401"></a>

## draco::CornerTable::num_corners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 76 · function

```
int draco::CornerTable::num_corners() const
```

AST · строки 76–78

```
77 Возвращает static_cast<int>(corner_to_vertex_map_.size())
```

<a id="sym-422402"></a>

## draco::CornerTable::num_faces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 79 · function

```
int draco::CornerTable::num_faces() const
```

AST · строки 79–81

```
80 Возвращает static_cast<int>(corner_to_vertex_map_.size() / 3)
```

<a id="sym-422403"></a>

## draco::CornerTable::Opposite

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 83 · function

```
CornerIndex draco::CornerTable::Opposite(CornerIndex corner) const
```

AST · строки 83–88

```
84 Если (corner == kInvalidCornerIndex)
85   Возвращает corner
87 Возвращает opposite_corners_[corner]
```

<a id="sym-422404"></a>

## draco::CornerTable::Next

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 89 · function

```
CornerIndex draco::CornerTable::Next(CornerIndex corner) const
```

AST · строки 89–94

```
90 Если (corner == kInvalidCornerIndex)
91   Возвращает corner
93 Возвращает LocalIndex(++corner) ? corner : corner - 3
```

<a id="sym-422405"></a>

## draco::CornerTable::Previous

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 95 · function

```
CornerIndex draco::CornerTable::Previous(CornerIndex corner) const
```

AST · строки 95–100

```
96 Если (corner == kInvalidCornerIndex)
97   Возвращает corner
99 Возвращает LocalIndex(corner) ? corner - 1 : corner + 2
```

<a id="sym-422406"></a>

## draco::CornerTable::Vertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 101 · function

```
VertexIndex draco::CornerTable::Vertex(CornerIndex corner) const
```

AST · строки 101–106

```
102 Если (corner == kInvalidCornerIndex)
103   Возвращает kInvalidVertexIndex
105 Возвращает ConfidentVertex(corner)
```

<a id="sym-422407"></a>

## draco::CornerTable::ConfidentVertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 107 · function

```
VertexIndex draco::CornerTable::ConfidentVertex(CornerIndex corner) const
```

AST · строки 107–111

```
108 Вызывает DRACO_DCHECK_GE(corner.value(), 0)
109 Вызывает DRACO_DCHECK_LT(corner.value(), num_corners())
110 Возвращает corner_to_vertex_map_[corner]
```

<a id="sym-422408"></a>

## draco::CornerTable::Face

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 112 · function

```
FaceIndex draco::CornerTable::Face(CornerIndex corner) const
```

AST · строки 112–117

```
113 Если (corner == kInvalidCornerIndex)
114   Возвращает kInvalidFaceIndex
116 Возвращает FaceIndex(corner.value() / 3)
```

<a id="sym-422409"></a>

## draco::CornerTable::FirstCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 118 · function

```
CornerIndex draco::CornerTable::FirstCorner(FaceIndex face) const
```

AST · строки 118–123

```
119 Если (face == kInvalidFaceIndex)
120   Возвращает kInvalidCornerIndex
122 Возвращает CornerIndex(face.value() * 3)
```

<a id="sym-422410"></a>

## draco::CornerTable::AllCorners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 124 · function

```
std::array<CornerIndex,3> draco::CornerTable::AllCorners(FaceIndex face) const
```

AST · строки 124–127

```
125 Объявляет — const CornerIndex ci = CornerIndex(face.value() * 3);
126 Возвращает {{ci, ci + 1, ci + 2}}
```

<a id="sym-422411"></a>

## draco::CornerTable::LocalIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 128 · function

```
int draco::CornerTable::LocalIndex(CornerIndex corner) const
```

AST · строки 128–128

```
128 Возвращает corner.value() % 3
```

<a id="sym-422412"></a>

## draco::CornerTable::FaceData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 130 · function

```
FaceType draco::CornerTable::FaceData(FaceIndex face) const
```

AST · строки 130–137

```
131 Объявляет — const CornerIndex first_corner = FirstCorner(face);
132 Объявляет — FaceType face_data;
133 Цикл — for (int i = 0; i < 3; ++i)
134   Записывает в face_data[i] значение corner_to_vertex_map_[first_corner + i]
136 Возвращает face_data
```

<a id="sym-422413"></a>

## draco::CornerTable::SetFaceData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 139 · function

```
void draco::CornerTable::SetFaceData(FaceIndex face,FaceType data)
```

AST · строки 139–145

```
140 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
141 Объявляет — const CornerIndex first_corner = FirstCorner(face);
142 Цикл — for (int i = 0; i < 3; ++i)
143   Записывает в corner_to_vertex_map_[first_corner + i] значение data[i]
```

<a id="sym-422414"></a>

## draco::CornerTable::LeftMostCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 150 · function

```
CornerIndex draco::CornerTable::LeftMostCorner(VertexIndex v) const
```

Возвращает результат индексирования vertex_corners_ значением v. Проверка допустимости индекса внутри оператора [] зависит от типа vertex_corners_.

AST · строки 150–152

```
151 Возвращает vertex_corners_[v]
```

<a id="sym-422415"></a>

## draco::CornerTable::VertexParent

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 155 · function

```
VertexIndex draco::CornerTable::VertexParent(VertexIndex vertex) const
```

AST · строки 155–160

```
156 Если (vertex.value() < static_cast<uint32_t>(num_original_vertices_))
157   Возвращает vertex
159 Возвращает non_manifold_vertex_parents_[vertex - num_original_vertices_]
```

<a id="sym-422416"></a>

## draco::CornerTable::IsValid

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 163 · function

```
bool draco::CornerTable::IsValid(CornerIndex c) const
```

AST · строки 163–165

```
164 Возвращает Vertex(c) != kInvalidVertexIndex
```

<a id="sym-422417"></a>

## draco::CornerTable::Valence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 169 · prototype

```
int draco::CornerTable::Valence(VertexIndex v) const
```

Комментарий исходника

```
Returns the valence (or degree) of a vertex.
Returns -1 if the given vertex index is not valid.
```

<a id="sym-422418"></a>

## draco::CornerTable::ConfidentValence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 171 · prototype

```
int draco::CornerTable::ConfidentValence(VertexIndex v) const
```

Комментарий исходника

```
Same as above but does not check for validity and does not return -1
```

<a id="sym-422419"></a>

## draco::CornerTable::Valence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 173 · function

```
int draco::CornerTable::Valence(CornerIndex c) const
```

AST · строки 173–178

```
174 Если (c == kInvalidCornerIndex)
175   Возвращает -1
177 Возвращает ConfidentValence(c)
```

<a id="sym-422420"></a>

## draco::CornerTable::ConfidentValence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 179 · function

```
int draco::CornerTable::ConfidentValence(CornerIndex c) const
```

AST · строки 179–182

```
180 Вызывает DRACO_DCHECK_LT(c.value(), num_corners())
181 Возвращает ConfidentValence(ConfidentVertex(c))
```

<a id="sym-422421"></a>

## draco::CornerTable::IsOnBoundary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 185 · function

```
bool draco::CornerTable::IsOnBoundary(VertexIndex vert) const
```

AST · строки 185–191

```
186 Объявляет — const CornerIndex corner = LeftMostCorner(vert);
187 Если (SwingLeft(corner) == kInvalidCornerIndex)
188   Возвращает true
190 Возвращает false
```

<a id="sym-422422"></a>

## draco::CornerTable::SwingRight

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 200 · function

```
CornerIndex draco::CornerTable::SwingRight(CornerIndex corner) const
```

AST · строки 200–202

```
201 Возвращает Previous(Opposite(Previous(corner)))
```

<a id="sym-422423"></a>

## draco::CornerTable::SwingLeft

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 205 · function

```
CornerIndex draco::CornerTable::SwingLeft(CornerIndex corner) const
```

AST · строки 205–207

```
206 Возвращает Next(Opposite(Next(corner)))
```

<a id="sym-422424"></a>

## draco::CornerTable::GetLeftCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 217 · function

```
CornerIndex draco::CornerTable::GetLeftCorner(CornerIndex corner_id) const
```

AST · строки 217–222

```
218 Если (corner_id == kInvalidCornerIndex)
219   Возвращает kInvalidCornerIndex
221 Возвращает Opposite(Previous(corner_id))
```

<a id="sym-422425"></a>

## draco::CornerTable::GetRightCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 223 · function

```
CornerIndex draco::CornerTable::GetRightCorner(CornerIndex corner_id) const
```

AST · строки 223–228

```
224 Если (corner_id == kInvalidCornerIndex)
225   Возвращает kInvalidCornerIndex
227 Возвращает Opposite(Next(corner_id))
```

<a id="sym-422426"></a>

## draco::CornerTable::NumNewVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 232 · function

```
int draco::CornerTable::NumNewVertices() const
```

AST · строки 232–232

```
232 Возвращает num_vertices() - num_original_vertices_
```

<a id="sym-422427"></a>

## draco::CornerTable::NumOriginalVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 233 · function

```
int draco::CornerTable::NumOriginalVertices() const
```

AST · строки 233–233

```
233 Возвращает num_original_vertices_
```

<a id="sym-422428"></a>

## draco::CornerTable::NumDegeneratedFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 236 · function

```
int draco::CornerTable::NumDegeneratedFaces() const
```

AST · строки 236–236

```
236 Возвращает num_degenerated_faces_
```

<a id="sym-422429"></a>

## draco::CornerTable::NumIsolatedVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 240 · function

```
int draco::CornerTable::NumIsolatedVertices() const
```

AST · строки 240–240

```
240 Возвращает num_isolated_vertices_
```

<a id="sym-422430"></a>

## draco::CornerTable::IsDegenerated

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 242 · prototype

```
bool draco::CornerTable::IsDegenerated(FaceIndex face) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422431"></a>

## draco::CornerTable::SetOppositeCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 247 · function

```
void draco::CornerTable::SetOppositeCorner(CornerIndex corner_id,CornerIndex opp_corner_id)
```

AST · строки 247–251

```
249 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
250 Записывает в opposite_corners_[corner_id] значение opp_corner_id
```

<a id="sym-422432"></a>

## draco::CornerTable::SetOppositeCorners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 254 · function

```
void draco::CornerTable::SetOppositeCorners(CornerIndex corner_0,CornerIndex corner_1)
```

AST · строки 254–262

```
255 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
256 Если (corner_0 != kInvalidCornerIndex)
257   Вызывает SetOppositeCorner(corner_0, corner_1)
259 Если (corner_1 != kInvalidCornerIndex)
260   Вызывает SetOppositeCorner(corner_1, corner_0)
```

<a id="sym-422433"></a>

## draco::CornerTable::MapCornerToVertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 265 · function

```
void draco::CornerTable::MapCornerToVertex(CornerIndex corner_id,VertexIndex vert_id)
```

AST · строки 265–268

```
266 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
267 Записывает в corner_to_vertex_map_[corner_id] значение vert_id
```

<a id="sym-422434"></a>

## draco::CornerTable::AddNewVertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 270 · function

```
VertexIndex draco::CornerTable::AddNewVertex()
```

AST · строки 270–275

```
271 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
273 Вызывает vertex_corners_.push_back(kInvalidCornerIndex)
274 Возвращает VertexIndex(static_cast<uint32_t>(vertex_corners_.size() - 1))
```

<a id="sym-422435"></a>

## draco::CornerTable::AddNewFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 279 · function

```
FaceIndex draco::CornerTable::AddNewFace(const std::array<VertexIndex,3> & vertices)
```

AST · строки 279–289

```
281 Объявляет — const FaceIndex new_face_index(num_faces());
282 Цикл — for (int i = 0; i < 3; ++i)
283   Вызывает corner_to_vertex_map_.push_back(vertices[i])
284   Вызывает SetLeftMostCorner(vertices[i], CornerIndex(corner_to_vertex_map_.size() - 1))
287 Вызывает opposite_corners_.resize(corner_to_vertex_map_.size(), kInvalidCornerIndex)
288 Возвращает new_face_index
```

<a id="sym-422436"></a>

## draco::CornerTable::SetLeftMostCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 292 · function

```
void draco::CornerTable::SetLeftMostCorner(VertexIndex vert,CornerIndex corner)
```

AST · строки 292–297

```
293 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
294 Если (vert != kInvalidVertexIndex)
295   Записывает в vertex_corners_[vert] значение corner
```

<a id="sym-422437"></a>

## draco::CornerTable::UpdateVertexToCornerMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 302 · function

```
void draco::CornerTable::UpdateVertexToCornerMap(VertexIndex vert)
```

AST · строки 302–317

```
303 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
304 Объявляет — const CornerIndex first_c = vertex_corners_[vert];
305 Если (first_c == kInvalidCornerIndex)
306   Завершает вызов без значения
308 Объявляет — CornerIndex act_c = SwingLeft(first_c);
309 Объявляет — CornerIndex c = first_c;
310 Цикл с условием — while (act_c != kInvalidCornerIndex && act_c != first_c)
311   Записывает в c значение act_c
312   Записывает в act_c значение SwingLeft(act_c)
314 Если (act_c != first_c)
315   Записывает в vertex_corners_[vert] значение c
```

<a id="sym-422438"></a>

## draco::CornerTable::SetNumVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 322 · function

```
void draco::CornerTable::SetNumVertices(int num_vertices)
```

AST · строки 322–325

```
323 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
324 Вызывает vertex_corners_.resize(num_vertices, kInvalidCornerIndex)
```

<a id="sym-422439"></a>

## draco::CornerTable::MakeVertexIsolated

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 328 · function

```
void draco::CornerTable::MakeVertexIsolated(VertexIndex vert)
```

AST · строки 328–331

```
329 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
330 Записывает в vertex_corners_[vert] значение kInvalidCornerIndex
```

<a id="sym-422440"></a>

## draco::CornerTable::IsVertexIsolated

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 334 · function

```
bool draco::CornerTable::IsVertexIsolated(VertexIndex v) const
```

AST · строки 334–336

```
335 Возвращает LeftMostCorner(v) == kInvalidCornerIndex
```

<a id="sym-422441"></a>

## draco::CornerTable::MakeFaceInvalid

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 339 · function

```
void draco::CornerTable::MakeFaceInvalid(FaceIndex face)
```

AST · строки 339–347

```
340 Вызывает DRACO_DCHECK(GetValenceCache().IsCacheEmpty())
341 Если (face != kInvalidFaceIndex)
342   Объявляет — const CornerIndex first_corner = FirstCorner(face);
343   Цикл — for (int i = 0; i < 3; ++i)
344     Записывает в corner_to_vertex_map_[first_corner + i] значение kInvalidVertexIndex
```

<a id="sym-422442"></a>

## draco::CornerTable::UpdateFaceToVertexMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 351 · prototype

```
void draco::CornerTable::UpdateFaceToVertexMap(const VertexIndex vertex)
```

Комментарий исходника

```
Updates mapping between faces and a vertex using the corners mapped to
the provided vertex.
```

<a id="sym-422443"></a>

## draco::CornerTable::GetValenceCache

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 359 · function

```
const draco::ValenceCache<CornerTable> & draco::CornerTable::GetValenceCache() const
```

Границы Ctags · строки 359–361

```
360 Возвращает valence_cache_
```

<a id="sym-422444"></a>

## draco::CornerTable::ComputeOppositeCorners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 366 · prototype

```
bool draco::CornerTable::ComputeOppositeCorners(int * num_vertices)
```

Комментарий исходника

```
Computes opposite corners mapping from the data stored in
|corner_to_vertex_map_|.
```

<a id="sym-422445"></a>

## draco::CornerTable::BreakNonManifoldEdges

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 371 · prototype

```
bool draco::CornerTable::BreakNonManifoldEdges()
```

Комментарий исходника

```
Finds and breaks non-manifold edges in the 1-ring neighborhood around
vertices (vertices themselves will be split in the ComputeVertexCorners()
function if necessary).
```

<a id="sym-422446"></a>

## draco::CornerTable::ComputeVertexCorners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table.h, строка 376 · prototype

```
bool draco::CornerTable::ComputeVertexCorners(int num_vertices)
```

Комментарий исходника

```
Computes the lookup map for going from a vertex to a corner. This method
can handle non-manifold vertices by splitting them into multiple manifold
vertices.
```

<a id="sym-422447"></a>

## draco::VertexRingIterator::VertexRingIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 36 · function

```
draco::VertexRingIterator::VertexRingIterator()
```

AST · строки 36–40

```
37 Инициализирует — : corner_table_(nullptr), start_corner_(kInvalidCornerIndex), corner_(start_corner_), left_traversal_(true)
40 Пустое тело функции.
```

<a id="sym-422448"></a>

## draco::VertexRingIterator::VertexRingIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 43 · function

```
draco::VertexRingIterator::VertexRingIterator(const CornerTableT * table,VertexIndex vert_id)
```

AST · строки 43–47

```
44 Инициализирует — : corner_table_(table), start_corner_(table->LeftMostCorner(vert_id)), corner_(start_corner_), left_traversal_(true)
47 Пустое тело функции.
```

<a id="sym-422449"></a>

## draco::VertexRingIterator::Vertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 50 · function

```
VertexIndex draco::VertexRingIterator::Vertex() const
```

AST · строки 50–54

```
51 Объявляет — CornerIndex ring_corner = left_traversal_ ? corner_table_->Previous(corner_) : corner_table_->Next(corner_);
53 Возвращает corner_table_->Vertex(ring_corner)
```

<a id="sym-422450"></a>

## draco::VertexRingIterator::EdgeCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 58 · function

```
CornerIndex draco::VertexRingIterator::EdgeCorner() const
```

AST · строки 58–61

```
59 Возвращает left_traversal_ ? corner_table_->Next(corner_) : corner_table_->Previous(corner_)
```

<a id="sym-422451"></a>

## draco::VertexRingIterator::End

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 64 · function

```
bool draco::VertexRingIterator::End() const
```

Результат определяет оператор == для левого операнда corner_ и правого операнда kInvalidCornerIndex.

AST · строки 64–64

```
64 Возвращает corner_ == kInvalidCornerIndex
```

<a id="sym-422452"></a>

## draco::VertexRingIterator::Next

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 67 · function

```
void draco::VertexRingIterator::Next()
```

AST · строки 67–83

```
68 Если (left_traversal_)
69   Записывает в corner_ значение corner_table_->SwingLeft(corner_)
70   Если (corner_ == kInvalidCornerIndex)
72     Записывает в corner_ значение start_corner_
73     Записывает в left_traversal_ значение false
74   Иначе
74     Если (corner_ == start_corner_)
76       Записывает в corner_ значение kInvalidCornerIndex
78 Иначе
81   Записывает в corner_ значение corner_table_->SwingRight(corner_)
```

<a id="sym-422453"></a>

## draco::VertexRingIterator::operator *

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 86 · function

```
value_type draco::VertexRingIterator::operator *() const
```

Возвращает результат Vertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает Vertex()
```

<a id="sym-422454"></a>

## draco::VertexRingIterator::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 87 · function

```
VertexRingIterator & draco::VertexRingIterator::operator ++()
```

Границы Ctags · строки 87–90

```
88 Вызывает Next()
89 Возвращает *this
```

<a id="sym-422455"></a>

## draco::VertexRingIterator::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 91 · function

```
VertexRingIterator draco::VertexRingIterator::operator ++(int)
```

AST · строки 91–95

```
92 Объявляет — const VertexRingIterator result = *this;
93 Операция — ++(*this)
94 Возвращает result
```

<a id="sym-422456"></a>

## draco::VertexRingIterator::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 96 · function

```
bool draco::VertexRingIterator::operator !=(const VertexRingIterator & other) const
```

AST · строки 96–98

```
97 Возвращает corner_ != other.corner_ || start_corner_ != other.start_corner_
```

<a id="sym-422457"></a>

## draco::VertexRingIterator::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 99 · function

```
bool draco::VertexRingIterator::operator ==(const VertexRingIterator & other) const
```

AST с фрагментами · строки 99–101

```
100 Возвращает !this->operator!=(other)
```

<a id="sym-422458"></a>

## draco::VertexRingIterator::EndIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 104 · function

```
VertexRingIterator draco::VertexRingIterator::EndIterator(VertexRingIterator other)
```

AST · строки 104–108

```
105 Объявляет — VertexRingIterator ret = other;
106 Записывает в ret.corner_ значение kInvalidCornerIndex
107 Возвращает ret
```

<a id="sym-422459"></a>

## draco::FaceAdjacencyIterator::FaceAdjacencyIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 132 · function

```
draco::FaceAdjacencyIterator::FaceAdjacencyIterator()
```

AST · строки 132–135

```
133 Инициализирует — : corner_table_(nullptr), start_corner_(kInvalidCornerIndex), corner_(start_corner_)
135 Пустое тело функции.
```

<a id="sym-422460"></a>

## draco::FaceAdjacencyIterator::FaceAdjacencyIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 138 · function

```
draco::FaceAdjacencyIterator::FaceAdjacencyIterator(const CornerTableT * table,FaceIndex face_id)
```

AST · строки 138–147

```
139 Инициализирует — : corner_table_(table), start_corner_(table->FirstCorner(face_id)), corner_(start_corner_)
144 Если (corner_table_->Opposite(corner_) == kInvalidCornerIndex)
145   Вызывает FindNextFaceNeighbor()
```

<a id="sym-422461"></a>

## draco::FaceAdjacencyIterator::Face

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 150 · function

```
FaceIndex draco::FaceAdjacencyIterator::Face() const
```

AST · строки 150–152

```
151 Возвращает corner_table_->Face(corner_table_->Opposite(corner_))
```

<a id="sym-422462"></a>

## draco::FaceAdjacencyIterator::End

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 155 · function

```
bool draco::FaceAdjacencyIterator::End() const
```

Результат определяет оператор == для левого операнда corner_ и правого операнда kInvalidCornerIndex.

AST · строки 155–155

```
155 Возвращает corner_ == kInvalidCornerIndex
```

<a id="sym-422463"></a>

## draco::FaceAdjacencyIterator::Next

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 158 · function

```
void draco::FaceAdjacencyIterator::Next()
```

Передаёт управление FindNextFaceNeighbor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает FindNextFaceNeighbor()
```

<a id="sym-422464"></a>

## draco::FaceAdjacencyIterator::operator *

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 161 · function

```
value_type draco::FaceAdjacencyIterator::operator *() const
```

Возвращает результат Face без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает Face()
```

<a id="sym-422465"></a>

## draco::FaceAdjacencyIterator::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 162 · function

```
FaceAdjacencyIterator & draco::FaceAdjacencyIterator::operator ++()
```

Границы Ctags · строки 162–165

```
163 Вызывает Next()
164 Возвращает *this
```

<a id="sym-422466"></a>

## draco::FaceAdjacencyIterator::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 166 · function

```
FaceAdjacencyIterator draco::FaceAdjacencyIterator::operator ++(int)
```

AST · строки 166–170

```
167 Объявляет — const FaceAdjacencyIterator result = *this;
168 Операция — ++(*this)
169 Возвращает result
```

<a id="sym-422467"></a>

## draco::FaceAdjacencyIterator::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 171 · function

```
bool draco::FaceAdjacencyIterator::operator !=(const FaceAdjacencyIterator & other) const
```

AST · строки 171–173

```
172 Возвращает corner_ != other.corner_ || start_corner_ != other.start_corner_
```

<a id="sym-422468"></a>

## draco::FaceAdjacencyIterator::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 174 · function

```
bool draco::FaceAdjacencyIterator::operator ==(const FaceAdjacencyIterator & other) const
```

AST с фрагментами · строки 174–176

```
175 Возвращает !this->operator!=(other)
```

<a id="sym-422469"></a>

## draco::FaceAdjacencyIterator::EndIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 179 · function

```
FaceAdjacencyIterator draco::FaceAdjacencyIterator::EndIterator(FaceAdjacencyIterator other)
```

AST · строки 179–183

```
180 Объявляет — FaceAdjacencyIterator ret = other;
181 Записывает в ret.corner_ значение kInvalidCornerIndex
182 Возвращает ret
```

<a id="sym-422470"></a>

## draco::FaceAdjacencyIterator::FindNextFaceNeighbor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 187 · function

```
void draco::FaceAdjacencyIterator::FindNextFaceNeighbor()
```

AST · строки 187–199

```
188 Цикл с условием — while (corner_ != kInvalidCornerIndex)
189   Записывает в corner_ значение corner_table_->Next(corner_)
190   Если (corner_ == start_corner_)
191     Записывает в corner_ значение kInvalidCornerIndex
192     Завершает вызов без значения
194   Если (corner_table_->Opposite(corner_) != kInvalidCornerIndex)
196     Завершает вызов без значения
```

<a id="sym-422471"></a>

## draco::VertexCornersIterator::VertexCornersIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 220 · function

```
draco::VertexCornersIterator::VertexCornersIterator()
```

AST · строки 220–224

```
221 Инициализирует — : corner_table_(nullptr), start_corner_(-1), corner_(start_corner_), left_traversal_(true)
224 Пустое тело функции.
```

<a id="sym-422472"></a>

## draco::VertexCornersIterator::VertexCornersIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 227 · function

```
draco::VertexCornersIterator::VertexCornersIterator(const CornerTableT * table,VertexIndex vert_id)
```

AST · строки 227–231

```
228 Инициализирует — : corner_table_(table), start_corner_(table->LeftMostCorner(vert_id)), corner_(start_corner_), left_traversal_(true)
231 Пустое тело функции.
```

<a id="sym-422473"></a>

## draco::VertexCornersIterator::VertexCornersIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 234 · function

```
draco::VertexCornersIterator::VertexCornersIterator(const CornerTableT * table,CornerIndex corner_id)
```

AST · строки 234–238

```
235 Инициализирует — : corner_table_(table), start_corner_(corner_id), corner_(start_corner_), left_traversal_(true)
238 Пустое тело функции.
```

<a id="sym-422474"></a>

## draco::VertexCornersIterator::Corner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 241 · function

```
CornerIndex draco::VertexCornersIterator::Corner() const
```

AST · строки 241–241

```
241 Возвращает corner_
```

<a id="sym-422475"></a>

## draco::VertexCornersIterator::End

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 244 · function

```
bool draco::VertexCornersIterator::End() const
```

Результат определяет оператор == для левого операнда corner_ и правого операнда kInvalidCornerIndex.

AST · строки 244–244

```
244 Возвращает corner_ == kInvalidCornerIndex
```

<a id="sym-422476"></a>

## draco::VertexCornersIterator::Next

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 247 · function

```
void draco::VertexCornersIterator::Next()
```

AST · строки 247–263

```
248 Если (left_traversal_)
249   Записывает в corner_ значение corner_table_->SwingLeft(corner_)
250   Если (corner_ == kInvalidCornerIndex)
252     Записывает в corner_ значение corner_table_->SwingRight(start_corner_)
253     Записывает в left_traversal_ значение false
254   Иначе
254     Если (corner_ == start_corner_)
256       Записывает в corner_ значение kInvalidCornerIndex
258 Иначе
261   Записывает в corner_ значение corner_table_->SwingRight(corner_)
```

<a id="sym-422477"></a>

## draco::VertexCornersIterator::operator *

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 266 · function

```
CornerIndex draco::VertexCornersIterator::operator *() const
```

Возвращает результат Corner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает Corner()
```

<a id="sym-422478"></a>

## draco::VertexCornersIterator::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 267 · function

```
VertexCornersIterator & draco::VertexCornersIterator::operator ++()
```

Границы Ctags · строки 267–270

```
268 Вызывает Next()
269 Возвращает *this
```

<a id="sym-422479"></a>

## draco::VertexCornersIterator::operator ++

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 271 · function

```
VertexCornersIterator draco::VertexCornersIterator::operator ++(int)
```

AST · строки 271–275

```
272 Объявляет — const VertexCornersIterator result = *this;
273 Операция — ++(*this)
274 Возвращает result
```

<a id="sym-422480"></a>

## draco::VertexCornersIterator::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 276 · function

```
bool draco::VertexCornersIterator::operator !=(const VertexCornersIterator & other) const
```

AST · строки 276–278

```
277 Возвращает corner_ != other.corner_ || start_corner_ != other.start_corner_
```

<a id="sym-422481"></a>

## draco::VertexCornersIterator::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 279 · function

```
bool draco::VertexCornersIterator::operator ==(const VertexCornersIterator & other) const
```

AST с фрагментами · строки 279–281

```
280 Возвращает !this->operator!=(other)
```

<a id="sym-422482"></a>

## draco::VertexCornersIterator::EndIterator

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 284 · function

```
VertexCornersIterator draco::VertexCornersIterator::EndIterator(VertexCornersIterator other)
```

AST · строки 284–288

```
285 Объявляет — VertexCornersIterator ret = other;
286 Записывает в ret.corner_ значение kInvalidCornerIndex
287 Возвращает ret
```

<a id="sym-422483"></a>

## draco::VertexCornersIterator::corner_table

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 291 · function

```
const CornerTableT * draco::VertexCornersIterator::corner_table() const
```

AST · строки 291–291

```
291 Возвращает corner_table_
```

<a id="sym-422484"></a>

## draco::VertexCornersIterator::start_corner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 292 · function

```
CornerIndex draco::VertexCornersIterator::start_corner() const
```

AST · строки 292–292

```
292 Возвращает start_corner_
```

<a id="sym-422485"></a>

## draco::VertexCornersIterator::corner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 293 · function

```
CornerIndex & draco::VertexCornersIterator::corner()
```

Границы Ctags · строки 293–293

```
293 Возвращает corner_
```

<a id="sym-422486"></a>

## draco::VertexCornersIterator::is_left_traversal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 294 · function

```
bool draco::VertexCornersIterator::is_left_traversal() const
```

AST · строки 294–294

```
294 Возвращает left_traversal_
```

<a id="sym-422487"></a>

## draco::VertexCornersIterator::swap_traversal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/corner_table_iterators.h, строка 295 · function

```
void draco::VertexCornersIterator::swap_traversal()
```

AST · строки 295–295

```
295 Записывает в left_traversal_ значение !left_traversal_
```

<a id="sym-422488"></a>

## draco::Mesh::Mesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 56 · prototype

```
draco::Mesh::Mesh()
```

Реализация для этой записи пока не установлена.

<a id="sym-422489"></a>

## draco::Mesh::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 60 · prototype

```
void draco::Mesh::Copy(const Mesh & src)
```

Комментарий исходника

```
Copies all data from the |src| mesh.
```

<a id="sym-422490"></a>

## draco::Mesh::AddFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 63 · function

```
void draco::Mesh::AddFace(const Face & face)
```

Передаёт управление faces_.push_back с аргументами face. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает faces_.push_back(face)
```

<a id="sym-422491"></a>

## draco::Mesh::SetFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 65 · function

```
void draco::Mesh::SetFace(FaceIndex face_id,const Face & face)
```

AST · строки 65–70

```
66 Если (face_id >= static_cast<uint32_t>(faces_.size()))
67   Вызывает faces_.resize(face_id.value() + 1, Face())
69 Записывает в faces_[face_id] значение face
```

<a id="sym-422492"></a>

## draco::Mesh::SetNumFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 74 · function

```
void draco::Mesh::SetNumFaces(size_t num_faces)
```

AST · строки 74–74

```
74 Вызывает faces_.resize(num_faces, Face())
```

<a id="sym-422493"></a>

## draco::Mesh::num_faces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 76 · function

```
FaceIndex::ValueType draco::Mesh::num_faces() const
```

AST · строки 76–78

```
77 Возвращает static_cast<uint32_t>(faces_.size())
```

<a id="sym-422494"></a>

## draco::Mesh::face

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 79 · function

```
const Face & draco::Mesh::face(FaceIndex face_id) const
```

Границы Ctags · строки 79–83

```
80 Вызывает DRACO_DCHECK_LE(0, face_id.value())
81 Вызывает DRACO_DCHECK_LT(face_id.value(), static_cast<int>(faces_.size()))
82 Возвращает faces_[face_id]
```

<a id="sym-422495"></a>

## draco::Mesh::SetAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 85 · function

```
void draco::Mesh::SetAttribute(int att_id,std::unique_ptr<PointAttribute> pa)
```

AST · строки 85–90

```
86 Вызывает PointCloud::SetAttribute(att_id, std::move(pa))
87 Если (static_cast<int>(attribute_data_.size()) <= att_id)
88   Вызывает attribute_data_.resize(att_id + 1)
```

<a id="sym-422496"></a>

## draco::Mesh::DeleteAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 92 · function

```
void draco::Mesh::DeleteAttribute(int att_id)
```

AST · строки 92–97

```
93 Вызывает PointCloud::DeleteAttribute(att_id)
94 Если (att_id >= 0 && att_id < static_cast<int>(attribute_data_.size()))
95   Вызывает attribute_data_.erase(attribute_data_.begin() + att_id)
```

<a id="sym-422497"></a>

## draco::Mesh::AddAttributeWithConnectivity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 107 · prototype

```
int32_t draco::Mesh::AddAttributeWithConnectivity(std::unique_ptr<PointAttribute> att,const IndexTypeVector<CornerIndex,AttributeValueIndex> & corner_to_value)
```

Комментарий исходника

```
Adds a point attribute |att| to the mesh and returns the index of the
newly inserted attribute. Attribute connectivity data is specified in
|corner_to_value| array that contains mapping between face corners and
attribute value indices.
The purpose of this function is to allow users to add attributes with
arbitrary connectivity to an existing mesh. New points will be
automatically created if needed.
```

<a id="sym-422498"></a>

## draco::Mesh::AddPerVertexAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 119 · prototype

```
int32_t draco::Mesh::AddPerVertexAttribute(std::unique_ptr<PointAttribute> att)
```

Комментарий исходника

```
Adds a point attribute |att| to the mesh and returns the index of the
newly inserted attribute. The inserted attribute must have the same
connectivity as the position attribute of the mesh (that is, the attribute
values are defined per-vertex). Each attribute value entry in |att|
corresponds to the corresponding attribute value entry in the position
attribute (AttributeValueIndex in both attributes refer to the same
spatial vertex).
Returns -1 in case of error.
```

<a id="sym-422499"></a>

## draco::Mesh::RemoveIsolatedPoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 123 · prototype

```
void draco::Mesh::RemoveIsolatedPoints()
```

Комментарий исходника

```
Removes points that are not mapped to any face of the mesh. All attribute
values are going to be removed as well.
```

<a id="sym-422500"></a>

## draco::Mesh::AddPerFaceAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 128 · prototype

```
int32_t draco::Mesh::AddPerFaceAttribute(std::unique_ptr<PointAttribute> att)
```

Комментарий исходника

```
Adds a point attribute |att| to the mesh and returns the index of the
newly inserted attribute. Attribute values are mapped 1:1 to face indices.
Returns -1 in case of error.
```

<a id="sym-422501"></a>

## draco::Mesh::GetAttributeElementType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 131 · function

```
MeshAttributeElementType draco::Mesh::GetAttributeElementType(int att_id) const
```

AST · строки 131–133

```
132 Возвращает attribute_data_[att_id].element_type
```

<a id="sym-422502"></a>

## draco::Mesh::SetAttributeElementType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 135 · function

```
void draco::Mesh::SetAttributeElementType(int att_id,MeshAttributeElementType et)
```

AST · строки 135–137

```
136 Записывает в attribute_data_[att_id].element_type значение et
```

<a id="sym-422503"></a>

## draco::Mesh::CornerToPointId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 140 · function

```
PointIndex draco::Mesh::CornerToPointId(int ci) const
```

AST · строки 140–145

```
141 Если (ci < 0 || static_cast<uint32_t>(ci) == kInvalidCornerIndex.value())
142   Возвращает kInvalidPointIndex
144 Возвращает this->face(FaceIndex(ci / 3))[ci % 3]
```

<a id="sym-422504"></a>

## draco::Mesh::CornerToPointId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 148 · function

```
PointIndex draco::Mesh::CornerToPointId(CornerIndex ci) const
```

AST · строки 148–150

```
149 Возвращает this->CornerToPointId(ci.value())
```

<a id="sym-422505"></a>

## draco::Mesh::AttributeData::AttributeData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 153 · function

```
draco::Mesh::AttributeData::AttributeData()
```

AST · строки 153–153

```
153 Инициализирует — : element_type(MESH_CORNER_ATTRIBUTE)
153 Пустое тело функции.
```

<a id="sym-422506"></a>

## draco::Mesh::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 158 · function

```
void draco::Mesh::SetName(const std::string & name)
```

Выполняет присваивание name_ из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–158

```
158 Записывает в name_ значение name
```

<a id="sym-422507"></a>

## draco::Mesh::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 159 · function

```
const std::string & draco::Mesh::GetName() const
```

Границы Ctags · строки 159–159

```
159 Возвращает name_
```

<a id="sym-422508"></a>

## draco::Mesh::GetMaterialLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 160 · function

```
const MaterialLibrary & draco::Mesh::GetMaterialLibrary() const
```

Границы Ctags · строки 160–162

```
161 Возвращает material_library_
```

<a id="sym-422509"></a>

## draco::Mesh::GetMaterialLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 163 · function

```
MaterialLibrary & draco::Mesh::GetMaterialLibrary()
```

Границы Ctags · строки 163–163

```
163 Возвращает material_library_
```

<a id="sym-422510"></a>

## draco::Mesh::RemoveUnusedMaterials

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 170 · prototype

```
void draco::Mesh::RemoveUnusedMaterials()
```

Комментарий исходника

```
Removes all materials that are not referenced by any face of the mesh.
Optional argument |remove_unused_material_indices| can be used to control
whether unusued material indices are removed as well (default = true).
If material indices are not removed, the unused material indices will
point to empty (default) materials.
```

<a id="sym-422511"></a>

## draco::Mesh::RemoveUnusedMaterials

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 171 · prototype

```
void draco::Mesh::RemoveUnusedMaterials(bool remove_unused_material_indices)
```

Реализация для этой записи пока не установлена.

<a id="sym-422512"></a>

## draco::Mesh::SetCompressionEnabled

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 174 · function

```
void draco::Mesh::SetCompressionEnabled(bool enabled)
```

Выполняет присваивание compression_enabled_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в compression_enabled_ значение enabled
```

<a id="sym-422513"></a>

## draco::Mesh::IsCompressionEnabled

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 175 · function

```
bool draco::Mesh::IsCompressionEnabled() const
```

AST · строки 175–175

```
175 Возвращает compression_enabled_
```

<a id="sym-422514"></a>

## draco::Mesh::SetCompressionOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 179 · function

```
void draco::Mesh::SetCompressionOptions(const DracoCompressionOptions & options)
```

Выполняет присваивание compression_options_ из options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–181

```
180 Записывает в compression_options_ значение options
```

<a id="sym-422515"></a>

## draco::Mesh::GetCompressionOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 182 · function

```
const DracoCompressionOptions & draco::Mesh::GetCompressionOptions() const
```

Границы Ctags · строки 182–184

```
183 Возвращает compression_options_
```

<a id="sym-422516"></a>

## draco::Mesh::GetCompressionOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 185 · function

```
DracoCompressionOptions & draco::Mesh::GetCompressionOptions()
```

Границы Ctags · строки 185–187

```
186 Возвращает compression_options_
```

<a id="sym-422517"></a>

## draco::Mesh::GetNonMaterialTextureLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 190 · function

```
const TextureLibrary & draco::Mesh::GetNonMaterialTextureLibrary() const
```

Границы Ctags · строки 190–192

```
191 Возвращает non_material_texture_library_
```

<a id="sym-422518"></a>

## draco::Mesh::GetNonMaterialTextureLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 193 · function

```
TextureLibrary & draco::Mesh::GetNonMaterialTextureLibrary()
```

Границы Ctags · строки 193–195

```
194 Возвращает non_material_texture_library_
```

<a id="sym-422519"></a>

## draco::Mesh::AddMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 198 · function

```
MeshFeaturesIndex draco::Mesh::AddMeshFeatures(std::unique_ptr<MeshFeatures> mesh_features)
```

AST · строки 198–203

```
200 Вызывает mesh_features_.push_back(std::move(mesh_features))
201 Вызывает mesh_features_material_mask_.push_back({})
202 Возвращает MeshFeaturesIndex(mesh_features_.size() - 1)
```

<a id="sym-422520"></a>

## draco::Mesh::NumMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 204 · function

```
int draco::Mesh::NumMeshFeatures() const
```

Возвращает результат mesh_features_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает mesh_features_.size()
```

<a id="sym-422521"></a>

## draco::Mesh::GetMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 205 · function

```
const MeshFeatures & draco::Mesh::GetMeshFeatures(MeshFeaturesIndex index) const
```

Границы Ctags · строки 205–207

```
206 Возвращает *mesh_features_[index]
```

<a id="sym-422522"></a>

## draco::Mesh::GetMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 208 · function

```
MeshFeatures & draco::Mesh::GetMeshFeatures(MeshFeaturesIndex index)
```

Границы Ctags · строки 208–210

```
209 Возвращает *mesh_features_[index]
```

<a id="sym-422523"></a>

## draco::Mesh::RemoveMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 211 · function

```
void draco::Mesh::RemoveMeshFeatures(MeshFeaturesIndex index)
```

AST · строки 211–215

```
212 Вызывает mesh_features_.erase(mesh_features_.begin() + index.value())
213 Вызывает mesh_features_material_mask_.erase(mesh_features_material_mask_.begin() + index.value())
```

<a id="sym-422524"></a>

## draco::Mesh::AddMeshFeaturesMaterialMask

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 220 · function

```
void draco::Mesh::AddMeshFeaturesMaterialMask(MeshFeaturesIndex index,int material_index)
```

AST · строки 220–223

```
222 Вызывает mesh_features_material_mask_[index].push_back(material_index)
```

<a id="sym-422525"></a>

## draco::Mesh::NumMeshFeaturesMaterialMasks

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 225 · function

```
size_t draco::Mesh::NumMeshFeaturesMaterialMasks(MeshFeaturesIndex index) const
```

AST · строки 225–227

```
226 Возвращает mesh_features_material_mask_[index].size()
```

<a id="sym-422526"></a>

## draco::Mesh::GetMeshFeaturesMaterialMask

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 228 · function

```
int draco::Mesh::GetMeshFeaturesMaterialMask(MeshFeaturesIndex index,int mask_index) const
```

AST · строки 228–231

```
230 Возвращает mesh_features_material_mask_[index][mask_index]
```

<a id="sym-422527"></a>

## draco::Mesh::UpdateMeshFeaturesTexturePointer

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 236 · prototype

```
void draco::Mesh::UpdateMeshFeaturesTexturePointer(const std::unordered_map<const Texture *,int> & texture_to_index_map,TextureLibrary * texture_library,MeshFeatures * mesh_features)
```

Комментарий исходника

```
Updates mesh features texture pointer to point to a new |texture_library|.
The current texture pointer is used to determine the texture index in the
new texture library via a given |texture_to_index_map|.
```

<a id="sym-422528"></a>

## draco::Mesh::CopyMeshFeaturesForMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 243 · prototype

```
void draco::Mesh::CopyMeshFeaturesForMaterial(const Mesh & source_mesh,Mesh * target_mesh,int material_index)
```

Комментарий исходника

```
Copies over mesh features from |source_mesh| and stores them in
|target_mesh| as long as the mesh features material mask is valid for
given |material_index|.
```

<a id="sym-422529"></a>

## draco::Mesh::GetStructuralMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 248 · function

```
const StructuralMetadata & draco::Mesh::GetStructuralMetadata() const
```

Границы Ctags · строки 248–250

```
249 Возвращает structural_metadata_
```

<a id="sym-422530"></a>

## draco::Mesh::GetStructuralMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 251 · function

```
StructuralMetadata & draco::Mesh::GetStructuralMetadata()
```

Границы Ctags · строки 251–251

```
251 Возвращает structural_metadata_
```

<a id="sym-422531"></a>

## draco::Mesh::ApplyPointIdDeduplication

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 259 · prototype

```
void draco::Mesh::ApplyPointIdDeduplication(const IndexTypeVector<PointIndex,PointIndex> & id_map,const std::vector<PointIndex> & unique_point_ids)
```

Комментарий исходника

```
Extends the point deduplication to face corners. This method is called from
the PointCloud::DeduplicatePointIds() and it remaps all point ids stored in
|faces_| to the new deduplicated point ids using the map |id_map|.
```

<a id="sym-422532"></a>

## draco::Mesh::faces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 266 · function

```
IndexTypeVector<FaceIndex,Face> & draco::Mesh::faces()
```

Границы Ctags · строки 266–266

```
266 Возвращает faces_
```

<a id="sym-422533"></a>

## draco::MeshHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh.h, строка 317 · function

```
size_t draco::MeshHasher::operator ()(const Mesh & mesh) const
```

AST · строки 317–327

```
318 Объявляет — PointCloudHasher pc_hasher;
319 Объявляет — size_t hash = pc_hasher(mesh);
321 Цикл — for (FaceIndex i(0); i < static_cast<uint32_t>(mesh.faces_.size()); ++i)
322   Цикл — for (int j = 0; j < 3; ++j)
323     Записывает в hash значение HashCombine(mesh.faces_[i][j].value(), hash)
326 Возвращает hash
```

<a id="sym-422534"></a>

## draco::MeshAreEquivalent::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 31 · prototype

```
bool draco::MeshAreEquivalent::operator ()(const Mesh & mesh0,const Mesh & mesh1)
```

Комментарий исходника

```
Returns true if both meshes are equivalent up to permutation of
the internal order of vertices. This includes all attributes.
```

<a id="sym-422535"></a>

## draco::MeshAreEquivalent::MeshInfo::MeshInfo

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 36 · function

```
draco::MeshAreEquivalent::MeshInfo::MeshInfo(const Mesh & in_mesh)
```

AST · строки 36–36

```
36 Инициализирует — : mesh(in_mesh)
36 Пустое тело функции.
```

<a id="sym-422536"></a>

## draco::MeshAreEquivalent::Init

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 43 · prototype

```
void draco::MeshAreEquivalent::Init(const Mesh & mesh0,const Mesh & mesh1)
```

Комментарий исходника

```
Prepare functor for actual comparison.
```

<a id="sym-422537"></a>

## draco::MeshAreEquivalent::GetPosition

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 46 · prototype

```
Vector3f draco::MeshAreEquivalent::GetPosition(const Mesh & mesh,FaceIndex f,int32_t c)
```

Комментарий исходника

```
Get position as Vector3f of corner c of face f.
```

<a id="sym-422538"></a>

## draco::MeshAreEquivalent::PrintPosition

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 48 · prototype

```
void draco::MeshAreEquivalent::PrintPosition(const Mesh & mesh,FaceIndex f,int32_t c)
```

Комментарий исходника

```
Internal helper function mostly for debugging.
```

<a id="sym-422539"></a>

## draco::MeshAreEquivalent::ComputeCornerIndexOfSmallestPointXYZ

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 50 · prototype

```
int32_t draco::MeshAreEquivalent::ComputeCornerIndexOfSmallestPointXYZ(const Mesh & mesh,FaceIndex f)
```

Комментарий исходника

```
Get the corner index of the lex smallest vertex of face f.
```

<a id="sym-422540"></a>

## draco::MeshAreEquivalent::FaceIndexLess::FaceIndexLess

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 56 · function

```
draco::MeshAreEquivalent::FaceIndexLess::FaceIndexLess(const MeshInfo & in_mesh_info)
```

AST · строки 56–57

```
57 Инициализирует — : mesh_info(in_mesh_info)
57 Пустое тело функции.
```

<a id="sym-422541"></a>

## draco::MeshAreEquivalent::FaceIndexLess::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 58 · prototype

```
bool draco::MeshAreEquivalent::FaceIndexLess::operator ()(FaceIndex f0,FaceIndex f1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422542"></a>

## draco::MeshAreEquivalent::InitCornerIndexOfSmallestPointXYZ

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 62 · prototype

```
void draco::MeshAreEquivalent::InitCornerIndexOfSmallestPointXYZ()
```

Реализация для этой записи пока не установлена.

<a id="sym-422543"></a>

## draco::MeshAreEquivalent::InitOrderedFaceIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_are_equivalent.h, строка 63 · prototype

```
void draco::MeshAreEquivalent::InitOrderedFaceIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-422544"></a>

## draco::MeshAttributeCornerTable::MeshAttributeCornerTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 32 · prototype

```
draco::MeshAttributeCornerTable::MeshAttributeCornerTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-422545"></a>

## draco::MeshAttributeCornerTable::InitEmpty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 33 · prototype

```
bool draco::MeshAttributeCornerTable::InitEmpty(const CornerTable * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-422546"></a>

## draco::MeshAttributeCornerTable::InitFromAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 34 · prototype

```
bool draco::MeshAttributeCornerTable::InitFromAttribute(const Mesh * mesh,const CornerTable * table,const PointAttribute * att)
```

Реализация для этой записи пока не установлена.

<a id="sym-422547"></a>

## draco::MeshAttributeCornerTable::AddSeamEdge

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 37 · prototype

```
void draco::MeshAttributeCornerTable::AddSeamEdge(CornerIndex opp_corner)
```

Реализация для этой записи пока не установлена.

<a id="sym-422548"></a>

## draco::MeshAttributeCornerTable::RecomputeVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 43 · prototype

```
bool draco::MeshAttributeCornerTable::RecomputeVertices(const Mesh * mesh,const PointAttribute * att)
```

Комментарий исходника

```
Recomputes vertices using the newly added seam edges (needs to be called
whenever the seam edges are updated).
|mesh| and |att| can be null, in which case mapping between vertices and
attribute value ids is set to identity.
```

<a id="sym-422549"></a>

## draco::MeshAttributeCornerTable::IsCornerOppositeToSeamEdge

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 45 · function

```
bool draco::MeshAttributeCornerTable::IsCornerOppositeToSeamEdge(CornerIndex corner) const
```

AST · строки 45–47

```
46 Возвращает is_edge_on_seam_[corner.value()]
```

<a id="sym-422550"></a>

## draco::MeshAttributeCornerTable::Opposite

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 49 · function

```
CornerIndex draco::MeshAttributeCornerTable::Opposite(CornerIndex corner) const
```

AST · строки 49–54

```
50 Если (corner == kInvalidCornerIndex || IsCornerOppositeToSeamEdge(corner))
51   Возвращает kInvalidCornerIndex
53 Возвращает corner_table_->Opposite(corner)
```

<a id="sym-422551"></a>

## draco::MeshAttributeCornerTable::Next

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 56 · function

```
CornerIndex draco::MeshAttributeCornerTable::Next(CornerIndex corner) const
```

Возвращает результат corner_table_->Next с аргументами corner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает corner_table_->Next(corner)
```

<a id="sym-422552"></a>

## draco::MeshAttributeCornerTable::Previous

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 60 · function

```
CornerIndex draco::MeshAttributeCornerTable::Previous(CornerIndex corner) const
```

Возвращает результат corner_table_->Previous с аргументами corner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает corner_table_->Previous(corner)
```

<a id="sym-422553"></a>

## draco::MeshAttributeCornerTable::IsCornerOnSeam

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 65 · function

```
bool draco::MeshAttributeCornerTable::IsCornerOnSeam(CornerIndex corner) const
```

AST · строки 65–67

```
66 Возвращает is_vertex_on_seam_[corner_table_->Vertex(corner).value()]
```

<a id="sym-422554"></a>

## draco::MeshAttributeCornerTable::GetLeftCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 71 · function

```
CornerIndex draco::MeshAttributeCornerTable::GetLeftCorner(CornerIndex corner) const
```

AST · строки 71–73

```
72 Возвращает Opposite(Previous(corner))
```

<a id="sym-422555"></a>

## draco::MeshAttributeCornerTable::GetRightCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 74 · function

```
CornerIndex draco::MeshAttributeCornerTable::GetRightCorner(CornerIndex corner) const
```

AST · строки 74–76

```
75 Возвращает Opposite(Next(corner))
```

<a id="sym-422556"></a>

## draco::MeshAttributeCornerTable::SwingRight

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 79 · function

```
CornerIndex draco::MeshAttributeCornerTable::SwingRight(CornerIndex corner) const
```

AST · строки 79–81

```
80 Возвращает Previous(Opposite(Previous(corner)))
```

<a id="sym-422557"></a>

## draco::MeshAttributeCornerTable::SwingLeft

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 84 · function

```
CornerIndex draco::MeshAttributeCornerTable::SwingLeft(CornerIndex corner) const
```

AST · строки 84–86

```
85 Возвращает Next(Opposite(Next(corner)))
```

<a id="sym-422558"></a>

## draco::MeshAttributeCornerTable::num_vertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 88 · function

```
int draco::MeshAttributeCornerTable::num_vertices() const
```

AST · строки 88–90

```
89 Возвращает static_cast<int>(vertex_to_attribute_entry_id_map_.size())
```

<a id="sym-422559"></a>

## draco::MeshAttributeCornerTable::num_faces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 91 · function

```
int draco::MeshAttributeCornerTable::num_faces() const
```

AST · строки 91–91

```
91 Возвращает static_cast<int>(corner_table_->num_faces())
```

<a id="sym-422560"></a>

## draco::MeshAttributeCornerTable::num_corners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 92 · function

```
int draco::MeshAttributeCornerTable::num_corners() const
```

Возвращает результат corner_table_->num_corners без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает corner_table_->num_corners()
```

<a id="sym-422561"></a>

## draco::MeshAttributeCornerTable::Vertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 94 · function

```
VertexIndex draco::MeshAttributeCornerTable::Vertex(CornerIndex corner) const
```

AST · строки 94–97

```
95 Вызывает DRACO_DCHECK_LT(corner.value(), corner_to_vertex_map_.size())
96 Возвращает ConfidentVertex(corner)
```

<a id="sym-422562"></a>

## draco::MeshAttributeCornerTable::ConfidentVertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 98 · function

```
VertexIndex draco::MeshAttributeCornerTable::ConfidentVertex(CornerIndex corner) const
```

AST · строки 98–100

```
99 Возвращает corner_to_vertex_map_[corner.value()]
```

<a id="sym-422563"></a>

## draco::MeshAttributeCornerTable::VertexParent

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 102 · function

```
VertexIndex draco::MeshAttributeCornerTable::VertexParent(VertexIndex vert) const
```

AST · строки 102–104

```
103 Возвращает VertexIndex(vertex_to_attribute_entry_id_map_[vert.value()].value())
```

<a id="sym-422564"></a>

## draco::MeshAttributeCornerTable::LeftMostCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 106 · function

```
CornerIndex draco::MeshAttributeCornerTable::LeftMostCorner(VertexIndex v) const
```

AST · строки 106–108

```
107 Возвращает vertex_to_left_most_corner_map_[v.value()]
```

<a id="sym-422565"></a>

## draco::MeshAttributeCornerTable::Face

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 110 · function

```
FaceIndex draco::MeshAttributeCornerTable::Face(CornerIndex corner) const
```

Возвращает результат corner_table_->Face с аргументами corner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–112

```
111 Возвращает corner_table_->Face(corner)
```

<a id="sym-422566"></a>

## draco::MeshAttributeCornerTable::FirstCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 114 · function

```
CornerIndex draco::MeshAttributeCornerTable::FirstCorner(FaceIndex face) const
```

Возвращает результат corner_table_->FirstCorner с аргументами face. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает corner_table_->FirstCorner(face)
```

<a id="sym-422567"></a>

## draco::MeshAttributeCornerTable::AllCorners

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 118 · function

```
std::array<CornerIndex,3> draco::MeshAttributeCornerTable::AllCorners(FaceIndex face) const
```

Возвращает результат corner_table_->AllCorners с аргументами face. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает corner_table_->AllCorners(face)
```

<a id="sym-422568"></a>

## draco::MeshAttributeCornerTable::IsOnBoundary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 122 · function

```
bool draco::MeshAttributeCornerTable::IsOnBoundary(VertexIndex vert) const
```

AST · строки 122–131

```
123 Объявляет — const CornerIndex corner = LeftMostCorner(vert);
124 Если (corner == kInvalidCornerIndex)
125   Возвращает true
127 Если (SwingLeft(corner) == kInvalidCornerIndex)
128   Возвращает true
130 Возвращает false
```

<a id="sym-422569"></a>

## draco::MeshAttributeCornerTable::IsDegenerated

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 133 · function

```
bool draco::MeshAttributeCornerTable::IsDegenerated(FaceIndex face) const
```

Возвращает результат corner_table_->IsDegenerated с аргументами face. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–137

```
136 Возвращает corner_table_->IsDegenerated(face)
```

<a id="sym-422570"></a>

## draco::MeshAttributeCornerTable::no_interior_seams

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 139 · function

```
bool draco::MeshAttributeCornerTable::no_interior_seams() const
```

AST · строки 139–139

```
139 Возвращает no_interior_seams_
```

<a id="sym-422571"></a>

## draco::MeshAttributeCornerTable::corner_table

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 140 · function

```
const CornerTable * draco::MeshAttributeCornerTable::corner_table() const
```

AST · строки 140–140

```
140 Возвращает corner_table_
```

<a id="sym-422572"></a>

## draco::MeshAttributeCornerTable::Valence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 147 · prototype

```
int draco::MeshAttributeCornerTable::Valence(VertexIndex v) const
```

Комментарий исходника

```
Returns the valence (or degree) of a vertex.
Returns -1 if the given vertex index is not valid.
```

<a id="sym-422573"></a>

## draco::MeshAttributeCornerTable::ConfidentValence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 149 · prototype

```
int draco::MeshAttributeCornerTable::ConfidentValence(VertexIndex v) const
```

Комментарий исходника

```
Same as above but does not check for validity and does not return -1
```

<a id="sym-422574"></a>

## draco::MeshAttributeCornerTable::Valence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 151 · function

```
int draco::MeshAttributeCornerTable::Valence(CornerIndex c) const
```

AST · строки 151–157

```
152 Вызывает DRACO_DCHECK_LT(c.value(), corner_table_->num_corners())
153 Если (c == kInvalidCornerIndex)
154   Возвращает -1
156 Возвращает ConfidentValence(c)
```

<a id="sym-422575"></a>

## draco::MeshAttributeCornerTable::ConfidentValence

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 158 · function

```
int draco::MeshAttributeCornerTable::ConfidentValence(CornerIndex c) const
```

AST · строки 158–161

```
159 Вызывает DRACO_DCHECK_LT(c.value(), corner_table_->num_corners())
160 Возвращает ConfidentValence(Vertex(c))
```

<a id="sym-422576"></a>

## draco::MeshAttributeCornerTable::GetValenceCache

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 169 · function

```
const ValenceCache<MeshAttributeCornerTable> & draco::MeshAttributeCornerTable::GetValenceCache() const
```

Границы Ctags · строки 169–171

```
170 Возвращает valence_cache_
```

<a id="sym-422577"></a>

## draco::MeshAttributeCornerTable::RecomputeVerticesInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_attribute_corner_table.h, строка 175 · prototype

```
bool draco::MeshAttributeCornerTable::RecomputeVerticesInternal(const Mesh * mesh,const PointAttribute * att)
```

Реализация для этой записи пока не установлена.

<a id="sym-422578"></a>

## draco::MeshCleanup::Cleanup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_cleanup.h, строка 50 · prototype

```
Status draco::MeshCleanup::Cleanup(Mesh * mesh,const MeshCleanupOptions & options)
```

Комментарий исходника

```
Performs in-place cleanup of the input mesh according to the input options.
```

<a id="sym-422579"></a>

## draco::MeshCleanup::RemoveDegeneratedFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_cleanup.h, строка 53 · prototype

```
void draco::MeshCleanup::RemoveDegeneratedFaces(Mesh * mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-422580"></a>

## draco::MeshCleanup::RemoveDuplicateFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_cleanup.h, строка 54 · prototype

```
void draco::MeshCleanup::RemoveDuplicateFaces(Mesh * mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-422581"></a>

## draco::MeshCleanup::RemoveUnusedAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_cleanup.h, строка 55 · prototype

```
void draco::MeshCleanup::RemoveUnusedAttributes(Mesh * mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-422582"></a>

## draco::MeshCleanup::MakeGeometryManifold

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_cleanup.h, строка 56 · prototype

```
Status draco::MeshCleanup::MakeGeometryManifold(Mesh * mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-422583"></a>

## draco::MeshConnectedComponents::MeshConnectedComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 29 · prototype

```
draco::MeshConnectedComponents::MeshConnectedComponents()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-422584"></a>

## draco::MeshConnectedComponents::FindConnectedComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 34 · prototype

```
void draco::MeshConnectedComponents::FindConnectedComponents(const CornerTableT * corner_table)
```

[Разбор связанной реализации](symbols-0423.md#sym-422595)

Комментарий исходника

```
Initializes the class with the component data of the input mesh. No other
method should be called before this one.
```

<a id="sym-422585"></a>

## draco::MeshConnectedComponents::NumConnectedComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 35 · function

```
int draco::MeshConnectedComponents::NumConnectedComponents() const
```

Возвращает результат components_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает components_.size()
```

<a id="sym-422586"></a>

## draco::MeshConnectedComponents::GetConnectedComponent

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 43 · function

```
const ConnectedComponent & draco::MeshConnectedComponents::GetConnectedComponent(int index) const
```

Возвращает результат индексирования components_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа components_.

Границы Ctags · строки 43–45

```
44 Возвращает components_[index]
```

<a id="sym-422587"></a>

## draco::MeshConnectedComponents::GetConnectedComponentIdAtVertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 49 · function

```
int draco::MeshConnectedComponents::GetConnectedComponentIdAtVertex(int vertex_id) const
```

Возвращает результат индексирования vertex_to_component_map_ значением vertex_id. Проверка допустимости индекса внутри оператора [] зависит от типа vertex_to_component_map_.

AST · строки 49–51

```
50 Возвращает vertex_to_component_map_[vertex_id]
```

<a id="sym-422588"></a>

## draco::MeshConnectedComponents::NumConnectedComponentVertices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 54 · function

```
int draco::MeshConnectedComponents::NumConnectedComponentVertices(int component_id) const
```

AST · строки 54–56

```
55 Возвращает components_[component_id].vertices.size()
```

<a id="sym-422589"></a>

## draco::MeshConnectedComponents::GetConnectedComponentVertex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 59 · function

```
int draco::MeshConnectedComponents::GetConnectedComponentVertex(int component_id,int i) const
```

AST · строки 59–61

```
60 Возвращает components_[component_id].vertices[i]
```

<a id="sym-422590"></a>

## draco::MeshConnectedComponents::GetConnectedComponentIdAtFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 65 · function

```
int draco::MeshConnectedComponents::GetConnectedComponentIdAtFace(int face_id) const
```

Возвращает результат индексирования face_to_component_map_ значением face_id. Проверка допустимости индекса внутри оператора [] зависит от типа face_to_component_map_.

AST · строки 65–67

```
66 Возвращает face_to_component_map_[face_id]
```

<a id="sym-422591"></a>

## draco::MeshConnectedComponents::NumConnectedComponentFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 70 · function

```
int draco::MeshConnectedComponents::NumConnectedComponentFaces(int component_id) const
```

AST · строки 70–72

```
71 Возвращает components_[component_id].faces.size()
```

<a id="sym-422592"></a>

## draco::MeshConnectedComponents::GetConnectedComponentFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 75 · function

```
int draco::MeshConnectedComponents::GetConnectedComponentFace(int component_id,int i) const
```

AST · строки 75–77

```
76 Возвращает components_[component_id].faces[i]
```

<a id="sym-422593"></a>

## draco::MeshConnectedComponents::NumConnectedComponentBoundaryEdges

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 80 · function

```
int draco::MeshConnectedComponents::NumConnectedComponentBoundaryEdges(int component_id) const
```

AST · строки 80–82

```
81 Возвращает components_[component_id].boundary_edges.size()
```

<a id="sym-422594"></a>

## draco::MeshConnectedComponents::GetConnectedComponentBoundaryEdge

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 85 · function

```
int draco::MeshConnectedComponents::GetConnectedComponentBoundaryEdge(int component_id,int i) const
```

AST · строки 85–87

```
86 Возвращает components_[component_id].boundary_edges[i]
```

<a id="sym-422595"></a>

## draco::MeshConnectedComponents::FindConnectedComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_connected_components.h, строка 97 · function

```
void draco::MeshConnectedComponents::FindConnectedComponents(const CornerTableT * corner_table)
```

AST · строки 97–157

```
99 Вызывает components_.clear()
100 Вызывает vertex_to_component_map_.assign(corner_table->num_vertices(), -1)
101 Вызывает face_to_component_map_.assign(corner_table->num_faces(), -1)
102 Вызывает boundary_corner_to_component_map_.assign(corner_table->num_corners(), -1)
103 Объявляет — std::vector<int> is_face_visited(corner_table->num_faces(), false);
104 Объявляет — std::vector<int> face_stack;
108 Цикл — for (int face_id = 0; face_id < corner_table->num_faces(); ++face_id)
109   Если (is_face_visited[face_id])
110     Переходит к следующей итерации — continue;
112   Если (corner_table->IsDegenerated(FaceIndex(face_id)))
113     Переходит к следующей итерации — continue;
115   Объявляет — const int component_id = components_.size();
116   Вызывает components_.push_back(ConnectedComponent())
117   Вызывает face_stack.push_back(face_id)
118   Записывает в is_face_visited[face_id] значение true
119   Цикл с условием — while (!face_stack.empty())
120     Объявляет — const int act_face_id = face_stack.back();
121     Если (face_to_component_map_[act_face_id] == -1)
122       Записывает в face_to_component_map_[act_face_id] значение component_id
123       Вызывает components_[component_id].faces.push_back(act_face_id)
125     Вызывает face_stack.pop_back()
127     Объявляет — std::array<CornerIndex, 3> corners = corner_table->AllCorners(FaceIndex(act_face_id));
129     Цикл — for (int c = 0; c < 3; ++c)
131       Объявляет — const int vertex_id = corner_table->Vertex(corners[c]).value();
132       Если (vertex_to_component_map_[vertex_id] == -1)
133         Записывает в vertex_to_component_map_[vertex_id] значение component_id
134         Вызывает components_[component_id].vertices.push_back(vertex_id)
137       Объявляет — const CornerIndex opp_corner = corner_table->Opposite(corners[c]);
138       Если (opp_corner == kInvalidCornerIndex)
139         Если (boundary_corner_to_component_map_[corners[c].value()] == -1)
140           Записывает в boundary_corner_to_component_map_[corners[c].value()] значение component_id
142           Вызывает components_[component_id].boundary_edges.push_back( corners[c].value())
145         Переходит к следующей итерации — continue;
148       Объявляет — const int opp_face_id = corner_table->Face(opp_corner).value();
149       Если (is_face_visited[opp_face_id])
150         Переходит к следующей итерации — continue;
152       Записывает в is_face_visited[opp_face_id] значение true
153       Вызывает face_stack.push_back(opp_face_id)
```

<a id="sym-422596"></a>

## draco::MeshFeatures::MeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 38 · prototype

```
draco::MeshFeatures::MeshFeatures()
```

Комментарий исходника

```
Creates an empty feature ID set that is associated neither with vertices,
nor with texture pixels, nor with property tables.
```

<a id="sym-422597"></a>

## draco::MeshFeatures::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 41 · prototype

```
void draco::MeshFeatures::Copy(const MeshFeatures & src)
```

Комментарий исходника

```
Copies all data from |src| mesh feature ID set.
```

<a id="sym-422598"></a>

## draco::MeshFeatures::SetLabel

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 44 · prototype

```
void draco::MeshFeatures::SetLabel(const std::string & label)
```

Комментарий исходника

```
Label assigned to this feature ID set.
```

<a id="sym-422599"></a>

## draco::MeshFeatures::GetLabel

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 45 · prototype

```
const std::string & draco::MeshFeatures::GetLabel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422600"></a>

## draco::MeshFeatures::SetFeatureCount

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 48 · prototype

```
void draco::MeshFeatures::SetFeatureCount(int feature_count)
```

Комментарий исходника

```
The number of unique features in this feature ID set.
```

<a id="sym-422601"></a>

## draco::MeshFeatures::GetFeatureCount

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 49 · prototype

```
int draco::MeshFeatures::GetFeatureCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422602"></a>

## draco::MeshFeatures::SetNullFeatureId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 53 · prototype

```
void draco::MeshFeatures::SetNullFeatureId(int null_feature_id)
```

Комментарий исходника

```
Non-negative null feature ID value indicating the absence of an associated
feature. The value of -1 indicates that the null feature ID is not set.
```

<a id="sym-422603"></a>

## draco::MeshFeatures::GetNullFeatureId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 54 · prototype

```
int draco::MeshFeatures::GetNullFeatureId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422604"></a>

## draco::MeshFeatures::SetAttributeIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 58 · prototype

```
void draco::MeshFeatures::SetAttributeIndex(int attribute_index)
```

Комментарий исходника

```
Index of the feature ID vertex attribute, e.g., 5 for an attribute named
_FEATURE_ID_5, or -1 if the feature ID is not associated with vertices.
```

<a id="sym-422605"></a>

## draco::MeshFeatures::GetAttributeIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 59 · prototype

```
int draco::MeshFeatures::GetAttributeIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422606"></a>

## draco::MeshFeatures::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 65 · prototype

```
void draco::MeshFeatures::SetTextureMap(const TextureMap & texture_map)
```

Комментарий исходника

```
Feature ID texture map and texture channels containing feature IDs
associated with texture pixels. Only used when |attribute_index_| is -1.
The RGBA channels are numbered from 0 to 3. See the glTF extension
documentation for reconstruction of feature ID from the channel values.
```

<a id="sym-422607"></a>

## draco::MeshFeatures::SetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 66 · prototype

```
void draco::MeshFeatures::SetTextureMap(Texture * texture,int tex_coord_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422608"></a>

## draco::MeshFeatures::GetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 67 · prototype

```
const TextureMap & draco::MeshFeatures::GetTextureMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422609"></a>

## draco::MeshFeatures::GetTextureMap

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 68 · prototype

```
TextureMap & draco::MeshFeatures::GetTextureMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-422610"></a>

## draco::MeshFeatures::SetTextureChannels

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 69 · prototype

```
void draco::MeshFeatures::SetTextureChannels(const std::vector<int> & texture_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-422611"></a>

## draco::MeshFeatures::GetTextureChannels

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 70 · prototype

```
const std::vector<int> & draco::MeshFeatures::GetTextureChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422612"></a>

## draco::MeshFeatures::GetTextureChannels

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 71 · prototype

```
std::vector<int> & draco::MeshFeatures::GetTextureChannels()
```

Реализация для этой записи пока не установлена.

<a id="sym-422613"></a>

## draco::MeshFeatures::SetPropertyTableIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 77 · prototype

```
void draco::MeshFeatures::SetPropertyTableIndex(int property_table_index)
```

Комментарий исходника

```
Non-negative index of the property table this feature ID set is associated
with. Property tables are defined in the EXT_structural_metadata glTF
extension. The value of -1 indicates that this feature ID set is not
associated with any property tables.
```

<a id="sym-422614"></a>

## draco::MeshFeatures::GetPropertyTableIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_features.h, строка 78 · prototype

```
int draco::MeshFeatures::GetPropertyTableIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422615"></a>

## draco::DEFINE_NEW_DRACO_INDEX_TYPE

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_indices.h, строка 28 · prototype

```
draco::DEFINE_NEW_DRACO_INDEX_TYPE(uint32_t,MeshFeaturesIndex)
```

[Одноимённые определения макроса](macros.md#macro-431)

Комментарий исходника

```
Index of a mesh feature ID set.
```

<a id="sym-422616"></a>

## draco::CreateCornerTableFromPositionAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_misc_functions.h, строка 29 · prototype

```
std::unique_ptr<CornerTable> draco::CreateCornerTableFromPositionAttribute(const Mesh * mesh)
```

Комментарий исходника

```
Creates a CornerTable from the position attribute of |mesh|. Returns nullptr
on error.
```

<a id="sym-422617"></a>

## draco::CreateCornerTableFromAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_misc_functions.h, строка 34 · prototype

```
std::unique_ptr<CornerTable> draco::CreateCornerTableFromAttribute(const Mesh * mesh,GeometryAttribute::Type type)
```

Комментарий исходника

```
Creates a CornerTable from the first named attribute of |mesh| with a given
type. Returns nullptr on error.
```

<a id="sym-422618"></a>

## draco::CreateCornerTableFromAllAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_misc_functions.h, строка 39 · prototype

```
std::unique_ptr<CornerTable> draco::CreateCornerTableFromAllAttributes(const Mesh * mesh)
```

Комментарий исходника

```
Creates a CornerTable from all attributes of |mesh|. Boundaries are
automatically introduced on all attribute seams. Returns nullptr on error.
```

<a id="sym-422619"></a>

## draco::IsCornerOppositeToAttributeSeam

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_misc_functions.h, строка 43 · function

```
bool draco::IsCornerOppositeToAttributeSeam(CornerIndex ci,const PointAttribute & att,const Mesh & mesh,const CornerTable & ct)
```

AST · строки 43–65

```
47 Объявляет — const CornerIndex opp_ci = ct.Opposite(ci);
48 Если (opp_ci == kInvalidCornerIndex)
49   Возвращает false
52 Объявляет — CornerIndex c0 = ct.Next(ci);
53 Объявляет — CornerIndex c1 = ct.Previous(opp_ci);
54 Если (att.mapped_index(mesh.CornerToPointId(c0)) != att.mapped_index(mesh.CornerToPointId(c1)))
56   Возвращает true
58 Записывает в c0 значение ct.Previous(ci)
59 Записывает в c1 значение ct.Next(opp_ci)
60 Если (att.mapped_index(mesh.CornerToPointId(c0)) != att.mapped_index(mesh.CornerToPointId(c1)))
62   Возвращает true
64 Возвращает false
```

<a id="sym-422620"></a>

## draco::ComputeInterpolatedAttributeValueOnMeshFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_misc_functions.h, строка 71 · function

```
InterpolatedVectorT draco::ComputeInterpolatedAttributeValueOnMeshFace(const Mesh & mesh,const PointAttribute & attribute,FaceIndex fi,const std::array<float,3> & barycentric_coord)
```

AST · строки 71–93

```
74 Объявляет — const Mesh::Face &face = mesh.face(fi);
76 Объявляет — InterpolatedVectorT val[3];
77 Цикл — for (int c = 0; c < 3; ++c)
78   Вызывает attribute.GetMappedValue(face[c], &(val[c][0]))
81 Объявляет — InterpolatedVectorT res;
82 Цикл — for (int d = 0; d < InterpolatedVectorT::dimension; ++d)
83   Объявляет — const float interpolated_component = barycentric_coord[0] * val[0][d] + barycentric_coord[1] * val[1][d] + barycentric_coord[2] * val[2][d];
86   Если (std::is_integral<typename InterpolatedVectorT::Scalar>::value)
87     Записывает в res[d] значение std::floor(interpolated_component + 0.5f)
88   Иначе
89     Записывает в res[d] значение interpolated_component
92 Возвращает res
```

<a id="sym-422621"></a>

## draco::MeshSplitter::MeshSplitter

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_splitter.h, строка 36 · prototype

```
draco::MeshSplitter::MeshSplitter()
```

Реализация для этой записи пока не установлена.

<a id="sym-422622"></a>

## draco::MeshSplitter::SetPreserveMaterials

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_splitter.h, строка 44 · function

```
void draco::MeshSplitter::SetPreserveMaterials(bool flag)
```

Выполняет присваивание preserve_materials_ из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в preserve_materials_ значение flag
```

<a id="sym-422623"></a>

## draco::MeshSplitter::SetRemoveUnusedMaterialIndices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_splitter.h, строка 55 · function

```
void draco::MeshSplitter::SetRemoveUnusedMaterialIndices(bool flag)
```

Выполняет присваивание remove_unused_material_indices_ из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–57

```
56 Записывает в remove_unused_material_indices_ значение flag
```

<a id="sym-422624"></a>

## draco::MeshSplitter::SetPreserveMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_splitter.h, строка 64 · function

```
void draco::MeshSplitter::SetPreserveMeshFeatures(bool flag)
```

Выполняет присваивание preserve_mesh_features_ из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в preserve_mesh_features_ значение flag
```

<a id="sym-422625"></a>

## draco::MeshSplitter::SplitMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_splitter.h, строка 73 · prototype

```
StatusOr<MeshVector> draco::MeshSplitter::SplitMesh(const Mesh & mesh,uint32_t split_attribute_id)
```

Комментарий исходника

```
Splits the input |mesh| according to attribute values stored in the
specified attribute. If the |mesh| contains faces, the attribute values
need to be defined per-face, that is, all points attached to a single face
must share the same attribute value. Meshes without faces are treated as
point clouds and the attribute values can be defined per-point. Each
attribute value (AttributeValueIndex) is mapped to a single output mesh. If
an AttributeValueIndex is unused, no mesh is created for the given value.
```

<a id="sym-422626"></a>

## draco::MeshSplitter::SplitMeshToComponents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_splitter.h, строка 79 · prototype

```
StatusOr<MeshVector> draco::MeshSplitter::SplitMeshToComponents(const Mesh & mesh,const MeshConnectedComponents & connected_components)
```

Комментарий исходника

```
Splits the input |mesh| into separate components defined in
|connected_components|. That is, all faces associated with a given
component index will be stored in the same mesh. The number of generated
meshes will correspond to |connected_components.NumConnectedComponents()|.
```

<a id="sym-422627"></a>

## draco::MeshSplitter::SplitMeshInternal

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_splitter.h, строка 91 · prototype

```
StatusOr<MeshVector> draco::MeshSplitter::SplitMeshInternal(const Mesh & mesh,int split_attribute_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-422628"></a>

## draco::MeshSplitter::FinalizeMeshes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_splitter.h, строка 94 · prototype

```
StatusOr<MeshVector> draco::MeshSplitter::FinalizeMeshes(const Mesh & mesh,const WorkData & work_data,MeshVector out_meshes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422629"></a>

## draco::MeshStripifier::MeshStripifier

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 35 · function

```
draco::MeshStripifier::MeshStripifier()
```

AST · строки 35–39

```
36 Инициализирует — : mesh_(nullptr), num_strips_(0), num_encoded_faces_(0), last_encoded_point_(kInvalidPointIndex)
39 Пустое тело функции.
```

<a id="sym-422630"></a>

## draco::MeshStripifier::GenerateTriangleStripsWithPrimitiveRestart

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 50 · prototype

```
bool draco::MeshStripifier::GenerateTriangleStripsWithPrimitiveRestart(const Mesh & mesh,IndexTypeT primitive_restart_index,OutputIteratorT out_it)
```

[Разбор связанной реализации](symbols-0423.md#sym-422639)

Комментарий исходника

```
Generate triangle strips for a given mesh and output them to the output
iterator |out_it|. In most cases |out_it| stores the values in a buffer
that can be used directly on the GPU. Note that the algorithm can generate
multiple strips to represent the whole mesh. In such cases multiple strips
are separated using a so called primitive restart index that is specified
by the |primitive_restart_index| (usually defined as the maximum allowed
value for the given type).
https://www.khronos.org/opengl/wiki/Vertex_Rendering#Primitive_Restart
```

<a id="sym-422631"></a>

## draco::MeshStripifier::GenerateTriangleStripsWithDegenerateTriangles

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 62 · prototype

```
bool draco::MeshStripifier::GenerateTriangleStripsWithDegenerateTriangles(const Mesh & mesh,OutputIteratorT out_it)
```

[Разбор связанной реализации](symbols-0423.md#sym-422640)

Комментарий исходника

```
The same as above but disjoint triangle strips are separated by degenerate
triangles instead of the primitive restart index. Degenerate triangles are
zero area triangles that are automatically discarded by the GPU. Using
degenerate triangles usually results in a slightly longer output indices
array compared to the similar triangle strips that use primitive restart
index. The advantage of this method is that it is supported by all hardware
and all relevant APIs (including WebGL 1.0).
```

<a id="sym-422632"></a>

## draco::MeshStripifier::num_strips

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 67 · function

```
int draco::MeshStripifier::num_strips() const
```

AST · строки 67–67

```
67 Возвращает num_strips_
```

<a id="sym-422633"></a>

## draco::MeshStripifier::Prepare

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 70 · function

```
bool draco::MeshStripifier::Prepare(const Mesh & mesh)
```

AST · строки 70–82

```
71 Записывает в mesh_ значение &mesh
72 Записывает в num_strips_ значение 0
73 Записывает в num_encoded_faces_ значение 0
74 Записывает в corner_table_ значение CreateCornerTableFromPositionAttribute(mesh_)
75 Если (corner_table_ == nullptr)
76   Возвращает false
80 Вызывает is_face_visited_.assign(mesh.num_faces(), false)
81 Возвращает true
```

<a id="sym-422634"></a>

## draco::MeshStripifier::FindLongestStripFromFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 86 · function

```
int draco::MeshStripifier::FindLongestStripFromFace(FaceIndex fi)
```

AST · строки 86–101

```
90 Объявляет — const CornerIndex first_ci = corner_table_->FirstCorner(fi);
91 Объявляет — int longest_strip_id = -1;
92 Объявляет — int longest_strip_length = 0;
93 Цикл — for (int i = 0; i < 3; ++i)
94   Вызывает GenerateStripsFromCorner(i, first_ci + i)
95   Если (strip_faces_[i].size() > longest_strip_length)
96     Записывает в longest_strip_length значение static_cast<int>(strip_faces_[i].size())
97     Записывает в longest_strip_id значение i
100 Возвращает longest_strip_id
```

<a id="sym-422635"></a>

## draco::MeshStripifier::StoreStrip

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 106 · function

```
void draco::MeshStripifier::StoreStrip(int local_strip_id,OutputIteratorT out_it)
```

AST · строки 106–136

```
107 Операция — ++num_strips_
109 Объявляет — const int num_strip_faces = strip_faces_[local_strip_id].size();
110 Объявляет — CornerIndex ci = strip_start_corners_[local_strip_id];
111 Цикл — for (int i = 0; i < num_strip_faces; ++i)
112   Объявляет — const FaceIndex fi = corner_table_->Face(ci);
113   Записывает в is_face_visited_[fi] значение true
114   Операция — ++num_encoded_faces_
116   Если (i == 0)
118     Записывает в *out_it++ значение CornerToPointIndex(ci).value()
119     Записывает в *out_it++ значение CornerToPointIndex(corner_table_->Next(ci)).value()
120     Записывает в last_encoded_point_ значение CornerToPointIndex(corner_table_->Previous(ci))
121     Записывает в *out_it++ значение last_encoded_point_.value()
122   Иначе
124     Записывает в last_encoded_point_ значение CornerToPointIndex(ci)
125     Записывает в *out_it++ значение last_encoded_point_.value()
128     Если (i & 1)
129       Записывает в ci значение corner_table_->Previous(ci)
130     Иначе
131       Записывает в ci значение corner_table_->Next(ci)
134   Записывает в ci значение corner_table_->Opposite(ci)
```

<a id="sym-422636"></a>

## draco::MeshStripifier::CornerToPointIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 138 · function

```
PointIndex draco::MeshStripifier::CornerToPointIndex(CornerIndex ci) const
```

Возвращает результат mesh_->CornerToPointId с аргументами ci. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
139 Возвращает mesh_->CornerToPointId(ci)
```

<a id="sym-422637"></a>

## draco::MeshStripifier::GetOppositeCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 144 · function

```
CornerIndex draco::MeshStripifier::GetOppositeCorner(CornerIndex ci) const
```

AST · строки 144–160

```
145 Объявляет — const CornerIndex oci = corner_table_->Opposite(ci);
146 Если (oci < 0)
147   Возвращает kInvalidCornerIndex
151 Если (CornerToPointIndex(corner_table_->Next(ci)) != CornerToPointIndex(corner_table_->Previous(oci)))
153   Возвращает kInvalidCornerIndex
155 Если (CornerToPointIndex(corner_table_->Previous(ci)) != CornerToPointIndex(corner_table_->Next(oci)))
157   Возвращает kInvalidCornerIndex
159 Возвращает oci
```

<a id="sym-422638"></a>

## draco::MeshStripifier::GenerateStripsFromCorner

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 162 · prototype

```
void draco::MeshStripifier::GenerateStripsFromCorner(int local_strip_id,CornerIndex ci)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 94](symbols-0423.md#sym-422634)

<a id="sym-422639"></a>

## draco::MeshStripifier::GenerateTriangleStripsWithPrimitiveRestart

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 181 · function

```
bool draco::MeshStripifier::GenerateTriangleStripsWithPrimitiveRestart(const Mesh & mesh,IndexTypeT primitive_restart_index,OutputIteratorT out_it)
```

AST · строки 181–205

```
184 Если (!Prepare(mesh))
185   Возвращает false
189 Цикл — for (FaceIndex fi(0); fi < mesh.num_faces(); ++fi)
190   Если (is_face_visited_[fi])
191     Переходит к следующей итерации — continue;
194   Объявляет — const int longest_strip_id = FindLongestStripFromFace(fi);
197   Если (num_strips_ > 0)
198     Записывает в *out_it++ значение primitive_restart_index
201   Вызывает StoreStrip(longest_strip_id, out_it)
204 Возвращает true
```

<a id="sym-422640"></a>

## draco::MeshStripifier::GenerateTriangleStripsWithDegenerateTriangles

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_stripifier.h, строка 208 · function

```
bool draco::MeshStripifier::GenerateTriangleStripsWithDegenerateTriangles(const Mesh & mesh,OutputIteratorT out_it)
```

AST · строки 208–254

```
210 Если (!Prepare(mesh))
211   Возвращает false
215 Цикл — for (FaceIndex fi(0); fi < mesh.num_faces(); ++fi)
216   Если (is_face_visited_[fi])
217     Переходит к следующей итерации — continue;
220   Объявляет — const int longest_strip_id = FindLongestStripFromFace(fi);
227   Если (num_strips_ > 0)
229     Записывает в *out_it++ значение last_encoded_point_.value()
233     Объявляет — const CornerIndex new_start_corner = strip_start_corners_[longest_strip_id];
235     Объявляет — const PointIndex new_start_point = CornerToPointIndex(new_start_corner);
236     Записывает в *out_it++ значение new_start_point.value()
237     Обновляет num_encoded_faces_ операцией += с 2
241     Если (num_encoded_faces_ & 1)
242       Записывает в *out_it++ значение new_start_point.value()
243       Обновляет num_encoded_faces_ операцией += с 1
250   Вызывает StoreStrip(longest_strip_id, out_it)
253 Возвращает true
```

<a id="sym-422641"></a>

## draco::MeshUtils::TransformMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 34 · prototype

```
void draco::MeshUtils::TransformMesh(const Eigen::Matrix4d & transform,Mesh * mesh)
```

Комментарий исходника

```
Transforms |mesh| using the |transform| matrix. The mesh is transformed
in-place.
```

<a id="sym-422642"></a>

## draco::MeshUtils::MergeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 38 · prototype

```
void draco::MeshUtils::MergeMetadata(const Mesh & src_mesh,Mesh * dst_mesh)
```

Комментарий исходника

```
Merges metadata from |src_mesh| to |dst_mesh|. Any metadata with the same
names are left unchanged.
```

<a id="sym-422643"></a>

## draco::MeshUtils::RemoveUnusedMeshFeatures

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 43 · prototype

```
Status draco::MeshUtils::RemoveUnusedMeshFeatures(Mesh * mesh)
```

Комментарий исходника

```
Removes unused MeshFeatures from |mesh|. If the |mesh| contains any mesh
feature textures, the textures must be owned by the |mesh| otherwise an
error is returned.
```

<a id="sym-422644"></a>

## draco::MeshUtils::FlipTextureUvValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 46 · prototype

```
bool draco::MeshUtils::FlipTextureUvValues(bool flip_u,bool flip_v,PointAttribute * att)
```

Комментарий исходника

```
Flips the UV values of |att|.
```

<a id="sym-422645"></a>

## draco::MeshUtils::CountDegenerateFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 51 · prototype

```
int draco::MeshUtils::CountDegenerateFaces(const Mesh & mesh,int att_id)
```

Комментарий исходника

```
Counts the number of degenerate faces in |mesh| for attribute |att_id|.
Returns < 0 if counting of degenerate faces is not supported for |att_id|.
```

<a id="sym-422646"></a>

## draco::MeshUtils::FindLowestTextureQuantization

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 62 · prototype

```
StatusOr<int> draco::MeshUtils::FindLowestTextureQuantization(const Mesh & mesh,const PointAttribute & pos_att,int pos_quantization_bits,const PointAttribute & tex_att,int tex_target_quantization_bits)
```

Комментарий исходника

```
Searches for the lowest texture quantization bits for |tex_att| that does
not introduce any new texture coordinate degenerate faces. The range for
the search is |tex_target_quantization_bits| - 29, inclusive. The function
does not count texture coordinate degenerate faces already in the source.
Nor does it count any new texture coordinate degenerate faces that are a
subset of new position degenerate faces created from the quantization of
|pos_att| using |pos_quantization_bits|. Returns the lowest quantization
bits within the specified range or zero signifying that it could not find a
quantization that did not cause any new degenerate faces.
```

<a id="sym-422647"></a>

## draco::MeshUtils::HasAutoGeneratedTangents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 69 · prototype

```
bool draco::MeshUtils::HasAutoGeneratedTangents(const Mesh & mesh)
```

Комментарий исходника

```
Helper function that checks whether a mesh has auto-generated tangents.
See go/tangents_and_draco_simplifier.
```

<a id="sym-422648"></a>

## draco::MeshUtils::TransformNormalizedAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 72 · prototype

```
void draco::MeshUtils::TransformNormalizedAttribute(const Eigen::Matrix3d & transform,PointAttribute * att)
```

Реализация для этой записи пока не установлена.

<a id="sym-422649"></a>

## draco::MeshUtils::CountDegenerateFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 76 · prototype

```
int draco::MeshUtils::CountDegenerateFaces(const Mesh & mesh,const PointAttribute & att)
```

Реализация для этой записи пока не установлена.

<a id="sym-422650"></a>

## draco::MeshUtils::ListDegenerateQuantizedFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 84 · prototype

```
std::vector<FaceIndex> draco::MeshUtils::ListDegenerateQuantizedFaces(const Mesh & mesh,const PointAttribute & att,float range,uint32_t max_quantized_value,bool quantized_degenerate_only)
```

Комментарий исходника

```
Returns a sorted list of degenerate faces for |att|. |att| must use |mesh|
for its connectivity. |range| and |max_quantized_value| are the values
passed into the quantizer. |quantized_degenerate_only|, is true will only
include degenerate faces caused by the quantization. Otherwise all
degenerate faces will be included, those made by the quantization and those
already in the source.
```

<a id="sym-422651"></a>

## draco::MeshUtils::ListDegenerateQuantizedFaces

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/mesh_utils.h, строка 94 · prototype

```
std::vector<FaceIndex> draco::MeshUtils::ListDegenerateQuantizedFaces(const Mesh & mesh,const PointAttribute & att,float range,uint32_t max_quantized_value,bool quantized_degenerate_only)
```

Комментарий исходника

```
Returns a sorted list of degenerate faces for |att|. |att_components_t| is
the component count for |att| as a VectorD. E.g. Vector2f, Vector3f, or
Vector4f. |quantized_components_t| is the quantized component count for
|att| as a VectorD. E.g. VectorD<int32_t, 2>, VectorD<int32_t, 3>, or
VectorD<int32_t, 4>.
```

<a id="sym-422652"></a>

## draco::TriangleSoupMeshBuilder::Start

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 42 · prototype

```
void draco::TriangleSoupMeshBuilder::Start(int num_faces)
```

Комментарий исходника

```
Starts mesh building for a given number of faces.
TODO(ostava): Currently it's necessary to select the correct number of
faces upfront. This should be generalized, but it will require us to
rewrite our attribute resizing functions.
```

<a id="sym-422653"></a>

## draco::TriangleSoupMeshBuilder::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 46 · prototype

```
void draco::TriangleSoupMeshBuilder::SetName(const std::string & name)
```

Комментарий исходника

```
Sets mesh name.
```

<a id="sym-422654"></a>

## draco::TriangleSoupMeshBuilder::AddAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 50 · prototype

```
int draco::TriangleSoupMeshBuilder::AddAttribute(GeometryAttribute::Type attribute_type,int8_t num_components,DataType data_type)
```

Комментарий исходника

```
Adds an empty attribute to the mesh. Returns the new attribute's id.
```

<a id="sym-422655"></a>

## draco::TriangleSoupMeshBuilder::AddAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 52 · prototype

```
int draco::TriangleSoupMeshBuilder::AddAttribute(GeometryAttribute::Type attribute_type,int8_t num_components,DataType data_type,bool normalized)
```

Реализация для этой записи пока не установлена.

<a id="sym-422656"></a>

## draco::TriangleSoupMeshBuilder::SetAttributeValuesForFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 56 · prototype

```
void draco::TriangleSoupMeshBuilder::SetAttributeValuesForFace(int att_id,FaceIndex face_id,const void * corner_value_0,const void * corner_value_1,const void * corner_value_2)
```

Комментарий исходника

```
Sets values for a given attribute on all corners of a given face.
```

<a id="sym-422657"></a>

## draco::TriangleSoupMeshBuilder::ConvertAndSetAttributeValuesForFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 65 · prototype

```
Status draco::TriangleSoupMeshBuilder::ConvertAndSetAttributeValuesForFace(int att_id,FaceIndex face_id,int input_num_components,const T * corner_value_0,const T * corner_value_1,const T * corner_value_2)
```

[Разбор связанной реализации](symbols-0423.md#sym-422662)

Комментарий исходника

```
Converts input values of type T into internal representation used by
|att_id|. Each input value needs to have |input_num_components| entries.
```

<a id="sym-422658"></a>

## draco::TriangleSoupMeshBuilder::SetPerFaceAttributeValueForFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 75 · prototype

```
void draco::TriangleSoupMeshBuilder::SetPerFaceAttributeValueForFace(int att_id,FaceIndex face_id,const void * value)
```

Комментарий исходника

```
Sets value for a per-face attribute. If all faces of a given attribute are
set with this method, the attribute will be marked as per-face, otherwise
it will be marked as per-corner attribute.
```

<a id="sym-422659"></a>

## draco::TriangleSoupMeshBuilder::AddMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 79 · function

```
void draco::TriangleSoupMeshBuilder::AddMetadata(std::unique_ptr<GeometryMetadata> metadata)
```

AST · строки 79–81

```
80 Вызывает mesh_->AddMetadata(std::move(metadata))
```

<a id="sym-422660"></a>

## draco::TriangleSoupMeshBuilder::AddAttributeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 84 · function

```
void draco::TriangleSoupMeshBuilder::AddAttributeMetadata(int32_t att_id,std::unique_ptr<AttributeMetadata> metadata)
```

AST · строки 84–87

```
86 Вызывает mesh_->AddAttributeMetadata(att_id, std::move(metadata))
```

<a id="sym-422661"></a>

## draco::TriangleSoupMeshBuilder::Finalize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 92 · prototype

```
std::unique_ptr<Mesh> draco::TriangleSoupMeshBuilder::Finalize()
```

Комментарий исходника

```
Finalizes the mesh or returns nullptr on error.
Once this function is called, the builder becomes invalid and cannot be
used until the method Start() is called again.
```

<a id="sym-422662"></a>

## draco::TriangleSoupMeshBuilder::ConvertAndSetAttributeValuesForFace

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/triangle_soup_mesh_builder.h, строка 102 · function

```
Status draco::TriangleSoupMeshBuilder::ConvertAndSetAttributeValuesForFace(int att_id,FaceIndex face_id,int input_num_components,const T * corner_value_0,const T * corner_value_1,const T * corner_value_2)
```

AST · строки 102–121

```
105 Объявляет — const int start_index = 3 * face_id.value();
106 Объявляет — PointAttribute *const att = mesh_->attribute(att_id);
107 Вызывает DRACO_RETURN_IF_ERROR( att->ConvertAndSetAttributeValue(AttributeValueIndex(start_index + 0), input_num_components, corner_value_0))
110 Вызывает DRACO_RETURN_IF_ERROR( att->ConvertAndSetAttributeValue(AttributeValueIndex(start_index + 1), input_num_components, corner_value_1))
113 Вызывает DRACO_RETURN_IF_ERROR( att->ConvertAndSetAttributeValue(AttributeValueIndex(start_index + 2), input_num_components, corner_value_2))
116 Вызывает mesh_->SetFace(face_id, {{PointIndex(start_index), PointIndex(start_index + 1), PointIndex(start_index + 2)}})
119 Записывает в attribute_element_types_[att_id] значение MESH_CORNER_ATTRIBUTE
120 Возвращает OkStatus()
```

<a id="sym-422663"></a>

## draco::ValenceCache::ValenceCache

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 35 · function

```
draco::ValenceCache::ValenceCache(const CornerTableT & table)
```

AST · строки 35–35

```
35 Инициализирует — : table_(table)
35 Пустое тело функции.
```

<a id="sym-422664"></a>

## draco::ValenceCache::ValenceFromCacheInaccurate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 38 · function

```
int8_t draco::ValenceCache::ValenceFromCacheInaccurate(CornerIndex c) const
```

AST · строки 38–43

```
39 Если (c == kInvalidCornerIndex)
40   Возвращает -1
42 Возвращает ValenceFromCacheInaccurate(table_.Vertex(c))
```

<a id="sym-422665"></a>

## draco::ValenceCache::ValenceFromCache

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 44 · function

```
int32_t draco::ValenceCache::ValenceFromCache(CornerIndex c) const
```

AST · строки 44–49

```
45 Если (c == kInvalidCornerIndex)
46   Возвращает -1
48 Возвращает ValenceFromCache(table_.Vertex(c))
```

<a id="sym-422666"></a>

## draco::ValenceCache::ConfidentValenceFromCache

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 51 · function

```
int32_t draco::ValenceCache::ConfidentValenceFromCache(VertexIndex v) const
```

AST · строки 51–55

```
52 Вызывает DRACO_DCHECK_LT(v.value(), table_.num_vertices())
53 Вызывает DRACO_DCHECK_EQ(vertex_valence_cache_32_bit_.size(), table_.num_vertices())
54 Возвращает vertex_valence_cache_32_bit_[v]
```

<a id="sym-422667"></a>

## draco::ValenceCache::CacheValencesInaccurate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 66 · function

```
void draco::ValenceCache::CacheValencesInaccurate() const
```

AST · строки 66–76

```
67 Если (vertex_valence_cache_8_bit_.size() == 0)
68   Объявляет — const VertexIndex vertex_count = VertexIndex(table_.num_vertices());
69   Вызывает vertex_valence_cache_8_bit_.resize(vertex_count.value())
70   Цикл — for (VertexIndex v = VertexIndex(0); v < vertex_count; v += 1)
71     Записывает в vertex_valence_cache_8_bit_[v] значение static_cast<int8_t>( (std::min)(static_cast<int32_t>(std::numeric_limits<int8_t>::max()), table_.Valence(v)))
```

<a id="sym-422668"></a>

## draco::ValenceCache::CacheValences

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 77 · function

```
void draco::ValenceCache::CacheValences() const
```

AST · строки 77–85

```
78 Если (vertex_valence_cache_32_bit_.size() == 0)
79   Объявляет — const VertexIndex vertex_count = VertexIndex(table_.num_vertices());
80   Вызывает vertex_valence_cache_32_bit_.resize(vertex_count.value())
81   Цикл — for (VertexIndex v = VertexIndex(0); v < vertex_count; v += 1)
82     Записывает в vertex_valence_cache_32_bit_[v] значение table_.Valence(v)
```

<a id="sym-422669"></a>

## draco::ValenceCache::ConfidentValenceFromCacheInaccurate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 87 · function

```
int8_t draco::ValenceCache::ConfidentValenceFromCacheInaccurate(CornerIndex c) const
```

AST · строки 87–90

```
88 Вызывает DRACO_DCHECK_GE(c.value(), 0)
89 Возвращает ConfidentValenceFromCacheInaccurate(table_.ConfidentVertex(c))
```

<a id="sym-422670"></a>

## draco::ValenceCache::ConfidentValenceFromCache

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 91 · function

```
int32_t draco::ValenceCache::ConfidentValenceFromCache(CornerIndex c) const
```

AST · строки 91–94

```
92 Вызывает DRACO_DCHECK_GE(c.value(), 0)
93 Возвращает ConfidentValenceFromCache(table_.ConfidentVertex(c))
```

<a id="sym-422671"></a>

## draco::ValenceCache::ValenceFromCacheInaccurate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 95 · function

```
int8_t draco::ValenceCache::ValenceFromCacheInaccurate(VertexIndex v) const
```

AST · строки 95–101

```
96 Вызывает DRACO_DCHECK_EQ(vertex_valence_cache_8_bit_.size(), table_.num_vertices())
97 Если (v == kInvalidVertexIndex || v.value() >= table_.num_vertices())
98   Возвращает -1
100 Возвращает ConfidentValenceFromCacheInaccurate(v)
```

<a id="sym-422672"></a>

## draco::ValenceCache::ConfidentValenceFromCacheInaccurate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 102 · function

```
int8_t draco::ValenceCache::ConfidentValenceFromCacheInaccurate(VertexIndex v) const
```

AST · строки 102–106

```
103 Вызывает DRACO_DCHECK_LT(v.value(), table_.num_vertices())
104 Вызывает DRACO_DCHECK_EQ(vertex_valence_cache_8_bit_.size(), table_.num_vertices())
105 Возвращает vertex_valence_cache_8_bit_[v]
```

<a id="sym-422673"></a>

## draco::ValenceCache::ValenceFromCache

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 109 · function

```
int32_t draco::ValenceCache::ValenceFromCache(VertexIndex v) const
```

AST · строки 109–115

```
110 Вызывает DRACO_DCHECK_EQ(vertex_valence_cache_32_bit_.size(), table_.num_vertices())
111 Если (v == kInvalidVertexIndex || v.value() >= table_.num_vertices())
112   Возвращает -1
114 Возвращает ConfidentValenceFromCache(v)
```

<a id="sym-422674"></a>

## draco::ValenceCache::ClearValenceCacheInaccurate

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 118 · function

```
void draco::ValenceCache::ClearValenceCacheInaccurate() const
```

AST · строки 118–122

```
119 Вызывает vertex_valence_cache_8_bit_.clear()
121 Вызывает IndexTypeVector<VertexIndex, int8_t>().swap(vertex_valence_cache_8_bit_)
```

<a id="sym-422675"></a>

## draco::ValenceCache::ClearValenceCache

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 123 · function

```
void draco::ValenceCache::ClearValenceCache() const
```

AST · строки 123–127

```
124 Вызывает vertex_valence_cache_32_bit_.clear()
126 Вызывает IndexTypeVector<VertexIndex, int32_t>().swap(vertex_valence_cache_32_bit_)
```

<a id="sym-422676"></a>

## draco::ValenceCache::IsCacheEmpty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/mesh/valence_cache.h, строка 129 · function

```
bool draco::ValenceCache::IsCacheEmpty() const
```

AST · строки 129–132

```
130 Возвращает vertex_valence_cache_8_bit_.size() == 0 && vertex_valence_cache_32_bit_.size() == 0
```

<a id="sym-422677"></a>

## draco::AttributeMetadata::AttributeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 27 · function

```
draco::AttributeMetadata::AttributeMetadata()
```

AST · строки 27–27

```
27 Инициализирует — : att_unique_id_(0)
27 Пустое тело функции.
```

<a id="sym-422678"></a>

## draco::AttributeMetadata::AttributeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 28 · prototype

```
draco::AttributeMetadata::AttributeMetadata(const AttributeMetadata & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422679"></a>

## draco::AttributeMetadata::AttributeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 29 · function

```
draco::AttributeMetadata::AttributeMetadata(const Metadata & metadata)
```

AST · строки 29–30

```
30 Инициализирует — : Metadata(metadata), att_unique_id_(0)
30 Пустое тело функции.
```

<a id="sym-422680"></a>

## draco::AttributeMetadata::set_att_unique_id

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 32 · function

```
void draco::AttributeMetadata::set_att_unique_id(uint32_t att_unique_id)
```

Выполняет присваивание att_unique_id_ из att_unique_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–34

```
33 Записывает в att_unique_id_ значение att_unique_id
```

<a id="sym-422681"></a>

## draco::AttributeMetadata::att_unique_id

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 36 · function

```
uint32_t draco::AttributeMetadata::att_unique_id() const
```

AST · строки 36–36

```
36 Возвращает att_unique_id_
```

<a id="sym-422682"></a>

## draco::AttributeMetadataHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 47 · function

```
size_t draco::AttributeMetadataHasher::operator ()(const AttributeMetadata & metadata) const
```

AST · строки 47–53

```
48 Объявляет — size_t hash = metadata.att_unique_id_;
49 Объявляет — MetadataHasher metadata_hasher;
50 Записывает в hash значение HashCombine(metadata_hasher(static_cast<const Metadata &>(metadata)), hash)
52 Возвращает hash
```

<a id="sym-422683"></a>

## draco::GeometryMetadata::GeometryMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 60 · function

```
draco::GeometryMetadata::GeometryMetadata()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-422684"></a>

## draco::GeometryMetadata::GeometryMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 61 · prototype

```
draco::GeometryMetadata::GeometryMetadata(const GeometryMetadata & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422685"></a>

## draco::GeometryMetadata::GeometryMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 62 · function

```
draco::GeometryMetadata::GeometryMetadata(const Metadata & metadata)
```

AST · строки 62–62

```
62 Инициализирует — : Metadata(metadata)
62 Пустое тело функции.
```

<a id="sym-422686"></a>

## draco::GeometryMetadata::GetAttributeMetadataByStringEntry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 64 · prototype

```
const AttributeMetadata * draco::GeometryMetadata::GetAttributeMetadataByStringEntry(const std::string & entry_name,const std::string & entry_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422687"></a>

## draco::GeometryMetadata::AddAttributeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 66 · prototype

```
bool draco::GeometryMetadata::AddAttributeMetadata(std::unique_ptr<AttributeMetadata> att_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422688"></a>

## draco::GeometryMetadata::DeleteAttributeMetadataByUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 68 · function

```
void draco::GeometryMetadata::DeleteAttributeMetadataByUniqueId(int32_t att_unique_id)
```

AST · строки 68–79

```
69 Если (att_unique_id < 0)
70   Завершает вызов без значения
72 Цикл — for (auto itr = att_metadatas_.begin(); itr != att_metadatas_.end(); ++itr)
74   Если (itr->get()->att_unique_id() == static_cast<uint32_t>(att_unique_id))
75     Вызывает att_metadatas_.erase(itr)
76     Завершает вызов без значения
```

<a id="sym-422689"></a>

## draco::GeometryMetadata::GetAttributeMetadataByUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 81 · function

```
const AttributeMetadata * draco::GeometryMetadata::GetAttributeMetadataByUniqueId(int32_t att_unique_id) const
```

AST · строки 81–96

```
83 Если (att_unique_id < 0)
84   Возвращает nullptr
89 Перебор — for (auto &&att_metadata : att_metadatas_)
90   Если (att_metadata->att_unique_id() == static_cast<uint32_t>(att_unique_id))
92     Возвращает att_metadata.get()
95 Возвращает nullptr
```

<a id="sym-422690"></a>

## draco::GeometryMetadata::attribute_metadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 98 · function

```
AttributeMetadata * draco::GeometryMetadata::attribute_metadata(int32_t att_unique_id)
```

AST · строки 98–112

```
99 Если (att_unique_id < 0)
100   Возвращает nullptr
105 Перебор — for (auto &&att_metadata : att_metadatas_)
106   Если (att_metadata->att_unique_id() == static_cast<uint32_t>(att_unique_id))
108     Возвращает att_metadata.get()
111 Возвращает nullptr
```

<a id="sym-422691"></a>

## draco::GeometryMetadata::attribute_metadatas

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 114 · function

```
const std::vector<std::unique_ptr<AttributeMetadata>> & draco::GeometryMetadata::attribute_metadatas() const
```

Границы Ctags · строки 114–117

```
116 Возвращает att_metadatas_
```

<a id="sym-422692"></a>

## draco::GeometryMetadataHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/geometry_metadata.h, строка 127 · function

```
size_t draco::GeometryMetadataHasher::operator ()(const GeometryMetadata & metadata) const
```

AST · строки 127–137

```
128 Объявляет — size_t hash = metadata.att_metadatas_.size();
129 Объявляет — AttributeMetadataHasher att_metadata_hasher;
130 Перебор — for (auto &&att_metadata : metadata.att_metadatas_)
131   Записывает в hash значение HashCombine(att_metadata_hasher(*att_metadata), hash)
133 Объявляет — MetadataHasher metadata_hasher;
134 Записывает в hash значение HashCombine(metadata_hasher(static_cast<const Metadata &>(metadata)), hash)
136 Возвращает hash
```

<a id="sym-422693"></a>

## draco::EntryValue::EntryValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 34 · function

```
draco::EntryValue::EntryValue(const DataTypeT & data)
```

AST · строки 34–38

```
35 Объявляет — const size_t data_type_size = sizeof(DataTypeT);
36 Вызывает data_.resize(data_type_size)
37 Вызывает memcpy(&data_[0], &data, data_type_size)
```

<a id="sym-422694"></a>

## draco::EntryValue::EntryValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 41 · function

```
draco::EntryValue::EntryValue(const std::vector<DataTypeT> & data)
```

AST · строки 41–45

```
42 Объявляет — const size_t total_size = sizeof(DataTypeT) * data.size();
43 Вызывает data_.resize(total_size)
44 Вызывает memcpy(&data_[0], &data[0], total_size)
```

<a id="sym-422695"></a>

## draco::EntryValue::EntryValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 47 · prototype

```
draco::EntryValue::EntryValue(const EntryValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-422696"></a>

## draco::EntryValue::EntryValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 48 · prototype

```
draco::EntryValue::EntryValue(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-422697"></a>

## draco::EntryValue::GetValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 51 · function

```
bool draco::EntryValue::GetValue(DataTypeT * value) const
```

AST · строки 51–58

```
52 Объявляет — const size_t data_type_size = sizeof(DataTypeT);
53 Если (data_type_size != data_.size())
54   Возвращает false
56 Вызывает memcpy(value, &data_[0], data_type_size)
57 Возвращает true
```

<a id="sym-422698"></a>

## draco::EntryValue::GetValue

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 61 · function

```
bool draco::EntryValue::GetValue(std::vector<DataTypeT> * value) const
```

AST · строки 61–72

```
62 Если (data_.empty())
63   Возвращает false
65 Объявляет — const size_t data_type_size = sizeof(DataTypeT);
66 Если (data_.size() % data_type_size != 0)
67   Возвращает false
69 Вызывает value->resize(data_.size() / data_type_size)
70 Вызывает memcpy(&value->at(0), &data_[0], data_.size())
71 Возвращает true
```

<a id="sym-422699"></a>

## draco::EntryValue::data

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 74 · function

```
const std::vector<uint8_t> & draco::EntryValue::data() const
```

Границы Ctags · строки 74–74

```
74 Возвращает data_
```

<a id="sym-422700"></a>

## draco::EntryValueHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 84 · function

```
size_t draco::EntryValueHasher::operator ()(const EntryValue & ev) const
```

AST · строки 84–90

```
85 Объявляет — size_t hash = ev.data_.size();
86 Цикл — for (size_t i = 0; i < ev.data_.size(); ++i)
87   Записывает в hash значение HashCombine(ev.data_[i], hash)
89 Возвращает hash
```

<a id="sym-422701"></a>

## draco::Metadata::Metadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 98 · function

```
draco::Metadata::Metadata()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-422702"></a>

## draco::Metadata::Metadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 99 · prototype

```
draco::Metadata::Metadata(const Metadata & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422703"></a>

## draco::Metadata::AddEntryInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 104 · prototype

```
void draco::Metadata::AddEntryInt(const std::string & name,int32_t value)
```

Комментарий исходника

```
In theory, we support all types of data as long as it could be serialized
to binary data. We provide the following functions for inserting and
accessing entries of common data types. For now, developers need to know
the type of entries they are requesting.
```

<a id="sym-422704"></a>

## draco::Metadata::GetEntryInt

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 108 · prototype

```
bool draco::Metadata::GetEntryInt(const std::string & name,int32_t * value) const
```

Комментарий исходника

```
Returns false if Metadata does not contain an entry with a key of |name|.
This function does not guarantee that entry's type is int32_t.
```

<a id="sym-422705"></a>

## draco::Metadata::AddEntryIntArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 110 · prototype

```
void draco::Metadata::AddEntryIntArray(const std::string & name,const std::vector<int32_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-422706"></a>

## draco::Metadata::GetEntryIntArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 115 · prototype

```
bool draco::Metadata::GetEntryIntArray(const std::string & name,std::vector<int32_t> * value) const
```

Комментарий исходника

```
Returns false if Metadata does not contain an entry with a key of |name|.
This function does not guarantee that entry's type is a vector of int32_t.
```

<a id="sym-422707"></a>

## draco::Metadata::AddEntryDouble

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 118 · prototype

```
void draco::Metadata::AddEntryDouble(const std::string & name,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-422708"></a>

## draco::Metadata::GetEntryDouble

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 122 · prototype

```
bool draco::Metadata::GetEntryDouble(const std::string & name,double * value) const
```

Комментарий исходника

```
Returns false if Metadata does not contain an entry with a key of |name|.
This function does not guarantee that entry's type is double.
```

<a id="sym-422709"></a>

## draco::Metadata::AddEntryDoubleArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 124 · prototype

```
void draco::Metadata::AddEntryDoubleArray(const std::string & name,const std::vector<double> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-422710"></a>

## draco::Metadata::GetEntryDoubleArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 129 · prototype

```
bool draco::Metadata::GetEntryDoubleArray(const std::string & name,std::vector<double> * value) const
```

Комментарий исходника

```
Returns false if Metadata does not contain an entry with a key of |name|.
This function does not guarantee that entry's type is a vector of double.
```

<a id="sym-422711"></a>

## draco::Metadata::AddEntryString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 132 · prototype

```
void draco::Metadata::AddEntryString(const std::string & name,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-422712"></a>

## draco::Metadata::GetEntryString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 136 · prototype

```
bool draco::Metadata::GetEntryString(const std::string & name,std::string * value) const
```

Комментарий исходника

```
Returns false if Metadata does not contain an entry with a key of |name|.
This function does not guarantee that entry's type is std::string.
```

<a id="sym-422713"></a>

## draco::Metadata::AddEntryBinary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 139 · prototype

```
void draco::Metadata::AddEntryBinary(const std::string & name,const std::vector<uint8_t> & value)
```

Комментарий исходника

```
Add a blob of data as an entry.
```

<a id="sym-422714"></a>

## draco::Metadata::GetEntryBinary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 144 · prototype

```
bool draco::Metadata::GetEntryBinary(const std::string & name,std::vector<uint8_t> * value) const
```

Комментарий исходника

```
Returns false if Metadata does not contain an entry with a key of |name|.
This function does not guarantee that entry's type is a vector of uint8_t.
```

<a id="sym-422715"></a>

## draco::Metadata::AddSubMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 147 · prototype

```
bool draco::Metadata::AddSubMetadata(const std::string & name,std::unique_ptr<Metadata> sub_metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422716"></a>

## draco::Metadata::GetSubMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 149 · prototype

```
const Metadata * draco::Metadata::GetSubMetadata(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422717"></a>

## draco::Metadata::sub_metadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 150 · prototype

```
Metadata * draco::Metadata::sub_metadata(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-422718"></a>

## draco::Metadata::RemoveEntry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 152 · prototype

```
void draco::Metadata::RemoveEntry(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-422719"></a>

## draco::Metadata::num_entries

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 154 · function

```
int draco::Metadata::num_entries() const
```

AST · строки 154–154

```
154 Возвращает static_cast<int>(entries_.size())
```

<a id="sym-422720"></a>

## draco::Metadata::entries

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 155 · function

```
const std::map<std::string,EntryValue> & draco::Metadata::entries() const
```

Границы Ctags · строки 155–155

```
155 Возвращает entries_
```

<a id="sym-422721"></a>

## draco::Metadata::sub_metadatas

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 156 · function

```
const std::map<std::string,std::unique_ptr<Metadata>> & draco::Metadata::sub_metadatas() const
```

Границы Ctags · строки 156–159

```
158 Возвращает sub_metadatas_
```

<a id="sym-422722"></a>

## draco::Metadata::AddEntry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 164 · function

```
void draco::Metadata::AddEntry(const std::string & entry_name,const DataTypeT & entry_value)
```

AST · строки 164–170

```
165 Объявляет — const auto itr = entries_.find(entry_name);
166 Если (itr != entries_.end())
167   Вызывает entries_.erase(itr)
169 Вызывает entries_.insert(std::make_pair(entry_name, EntryValue(entry_value)))
```

<a id="sym-422723"></a>

## draco::Metadata::GetEntry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 174 · function

```
bool draco::Metadata::GetEntry(const std::string & entry_name,DataTypeT * entry_value) const
```

AST · строки 174–180

```
175 Объявляет — const auto itr = entries_.find(entry_name);
176 Если (itr == entries_.end())
177   Возвращает false
179 Возвращает itr->second.GetValue(entry_value)
```

<a id="sym-422724"></a>

## draco::MetadataHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata.h, строка 190 · function

```
size_t draco::MetadataHasher::operator ()(const Metadata & metadata) const
```

AST · строки 190–204

```
191 Объявляет — size_t hash = HashCombine(metadata.entries_.size(), metadata.sub_metadatas_.size());
193 Объявляет — EntryValueHasher entry_value_hasher;
194 Перебор — for (const auto &entry : metadata.entries_)
195   Записывает в hash значение HashCombine(entry.first, hash)
196   Записывает в hash значение HashCombine(entry_value_hasher(entry.second), hash)
198 Объявляет — MetadataHasher metadata_hasher;
199 Перебор — for (auto &&sub_metadata : metadata.sub_metadatas_)
200   Записывает в hash значение HashCombine(sub_metadata.first, hash)
201   Записывает в hash значение HashCombine(metadata_hasher(*sub_metadata.second), hash)
203 Возвращает hash
```

<a id="sym-422725"></a>

## draco::MetadataDecoder::MetadataDecoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_decoder.h, строка 27 · prototype

```
draco::MetadataDecoder::MetadataDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-422726"></a>

## draco::MetadataDecoder::DecodeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_decoder.h, строка 28 · prototype

```
bool draco::MetadataDecoder::DecodeMetadata(DecoderBuffer * in_buffer,Metadata * metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422727"></a>

## draco::MetadataDecoder::DecodeGeometryMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_decoder.h, строка 29 · prototype

```
bool draco::MetadataDecoder::DecodeGeometryMetadata(DecoderBuffer * in_buffer,GeometryMetadata * metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422728"></a>

## draco::MetadataDecoder::DecodeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_decoder.h, строка 33 · prototype

```
bool draco::MetadataDecoder::DecodeMetadata(Metadata * metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422729"></a>

## draco::MetadataDecoder::DecodeEntries

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_decoder.h, строка 34 · prototype

```
bool draco::MetadataDecoder::DecodeEntries(Metadata * metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422730"></a>

## draco::MetadataDecoder::DecodeEntry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_decoder.h, строка 35 · prototype

```
bool draco::MetadataDecoder::DecodeEntry(Metadata * metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422731"></a>

## draco::MetadataDecoder::DecodeName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_decoder.h, строка 36 · prototype

```
bool draco::MetadataDecoder::DecodeName(std::string * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-422732"></a>

## draco::MetadataEncoder::MetadataEncoder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_encoder.h, строка 28 · function

```
draco::MetadataEncoder::MetadataEncoder()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-422733"></a>

## draco::MetadataEncoder::EncodeGeometryMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_encoder.h, строка 30 · prototype

```
bool draco::MetadataEncoder::EncodeGeometryMetadata(EncoderBuffer * out_buffer,const GeometryMetadata * metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422734"></a>

## draco::MetadataEncoder::EncodeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_encoder.h, строка 32 · prototype

```
bool draco::MetadataEncoder::EncodeMetadata(EncoderBuffer * out_buffer,const Metadata * metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422735"></a>

## draco::MetadataEncoder::EncodeAttributeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_encoder.h, строка 35 · prototype

```
bool draco::MetadataEncoder::EncodeAttributeMetadata(EncoderBuffer * out_buffer,const AttributeMetadata * metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-422736"></a>

## draco::MetadataEncoder::EncodeString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/metadata_encoder.h, строка 37 · prototype

```
bool draco::MetadataEncoder::EncodeString(EncoderBuffer * out_buffer,const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-422737"></a>

## draco::PropertyTable::Schema::Object::Object

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 44 · function

```
draco::PropertyTable::Schema::Object::Object()
```

AST · строки 44–44

```
44 Инициализирует — : Object("")
44 Пустое тело функции.
```

<a id="sym-422738"></a>

## draco::PropertyTable::Schema::Object::Object

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 45 · function

```
draco::PropertyTable::Schema::Object::Object(const std::string & name)
```

AST · строки 45–46

```
46 Инициализирует — : name_(name), type_(OBJECT), integer_(0), boolean_(false)
46 Пустое тело функции.
```

<a id="sym-422739"></a>

## draco::PropertyTable::Schema::Object::Object

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 47 · function

```
draco::PropertyTable::Schema::Object::Object(const std::string & name,const std::string & value)
```

AST · строки 47–49

```
47 Инициализирует — : Object(name)
48 Вызывает SetString(value)
```

<a id="sym-422740"></a>

## draco::PropertyTable::Schema::Object::Object

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 50 · function

```
draco::PropertyTable::Schema::Object::Object(const std::string & name,const char * value)
```

AST · строки 50–52

```
50 Инициализирует — : Object(name)
51 Вызывает SetString(value)
```

<a id="sym-422741"></a>

## draco::PropertyTable::Schema::Object::Object

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 53 · function

```
draco::PropertyTable::Schema::Object::Object(const std::string & name,int value)
```

AST · строки 53–55

```
53 Инициализирует — : Object(name)
54 Вызывает SetInteger(value)
```

<a id="sym-422742"></a>

## draco::PropertyTable::Schema::Object::Object

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 56 · function

```
draco::PropertyTable::Schema::Object::Object(const std::string & name,bool value)
```

AST · строки 56–58

```
56 Инициализирует — : Object(name)
57 Вызывает SetBoolean(value)
```

<a id="sym-422743"></a>

## draco::PropertyTable::Schema::Object::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 61 · prototype

```
bool draco::PropertyTable::Schema::Object::operator ==(const Object & other) const
```

Комментарий исходника

```
Methods for comparing two objects.
```

<a id="sym-422744"></a>

## draco::PropertyTable::Schema::Object::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 62 · function

```
bool draco::PropertyTable::Schema::Object::operator !=(const Object & other) const
```

AST · строки 62–62

```
62 Возвращает !(*this == other)
```

<a id="sym-422745"></a>

## draco::PropertyTable::Schema::Object::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 65 · prototype

```
void draco::PropertyTable::Schema::Object::Copy(const Object & src)
```

Комментарий исходника

```
Method for copying the object.
```

<a id="sym-422746"></a>

## draco::PropertyTable::Schema::Object::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 68 · function

```
const std::string & draco::PropertyTable::Schema::Object::GetName() const
```

Границы Ctags · строки 68–68

```
68 Возвращает name_
```

<a id="sym-422747"></a>

## draco::PropertyTable::Schema::Object::GetType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 69 · function

```
Type draco::PropertyTable::Schema::Object::GetType() const
```

AST · строки 69–69

```
69 Возвращает type_
```

<a id="sym-422748"></a>

## draco::PropertyTable::Schema::Object::GetObjects

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 72 · function

```
const std::vector<Object> & draco::PropertyTable::Schema::Object::GetObjects() const
```

Границы Ctags · строки 72–72

```
72 Возвращает objects_
```

<a id="sym-422749"></a>

## draco::PropertyTable::Schema::Object::GetArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 73 · function

```
const std::vector<Object> & draco::PropertyTable::Schema::Object::GetArray() const
```

Границы Ctags · строки 73–73

```
73 Возвращает array_
```

<a id="sym-422750"></a>

## draco::PropertyTable::Schema::Object::GetString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 74 · function

```
const std::string & draco::PropertyTable::Schema::Object::GetString() const
```

Границы Ctags · строки 74–74

```
74 Возвращает string_
```

<a id="sym-422751"></a>

## draco::PropertyTable::Schema::Object::GetInteger

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 75 · function

```
int draco::PropertyTable::Schema::Object::GetInteger() const
```

AST · строки 75–75

```
75 Возвращает integer_
```

<a id="sym-422752"></a>

## draco::PropertyTable::Schema::Object::GetBoolean

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 76 · function

```
bool draco::PropertyTable::Schema::Object::GetBoolean() const
```

AST · строки 76–76

```
76 Возвращает boolean_
```

<a id="sym-422753"></a>

## draco::PropertyTable::Schema::Object::SetObjects

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 79 · function

```
std::vector<Object> & draco::PropertyTable::Schema::Object::SetObjects()
```

Границы Ctags · строки 79–82

```
80 Записывает в type_ значение OBJECT
81 Возвращает objects_
```

<a id="sym-422754"></a>

## draco::PropertyTable::Schema::Object::SetArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 83 · function

```
std::vector<Object> & draco::PropertyTable::Schema::Object::SetArray()
```

Границы Ctags · строки 83–86

```
84 Записывает в type_ значение ARRAY
85 Возвращает array_
```

<a id="sym-422755"></a>

## draco::PropertyTable::Schema::Object::SetString

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 87 · function

```
void draco::PropertyTable::Schema::Object::SetString(const std::string & value)
```

AST · строки 87–90

```
88 Записывает в type_ значение STRING
89 Записывает в string_ значение value
```

<a id="sym-422756"></a>

## draco::PropertyTable::Schema::Object::SetInteger

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 91 · function

```
void draco::PropertyTable::Schema::Object::SetInteger(int value)
```

AST · строки 91–94

```
92 Записывает в type_ значение INTEGER
93 Записывает в integer_ значение value
```

<a id="sym-422757"></a>

## draco::PropertyTable::Schema::Object::SetBoolean

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 95 · function

```
void draco::PropertyTable::Schema::Object::SetBoolean(bool value)
```

AST · строки 95–98

```
96 Записывает в type_ значение BOOLEAN
97 Записывает в boolean_ значение value
```

<a id="sym-422758"></a>

## draco::PropertyTable::Schema::Schema

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 111 · function

```
draco::PropertyTable::Schema::Schema()
```

AST · строки 111–111

```
111 Инициализирует — : json("schema")
111 Пустое тело функции.
```

<a id="sym-422759"></a>

## draco::PropertyTable::Schema::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 114 · function

```
bool draco::PropertyTable::Schema::operator ==(const Schema & other) const
```

Результат определяет оператор == для левого операнда json и правого операнда other.json.

AST · строки 114–114

```
114 Возвращает json == other.json
```

<a id="sym-422760"></a>

## draco::PropertyTable::Schema::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 115 · function

```
bool draco::PropertyTable::Schema::operator !=(const Schema & other) const
```

AST · строки 115–115

```
115 Возвращает !(*this == other)
```

<a id="sym-422761"></a>

## draco::PropertyTable::Schema::Empty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 118 · function

```
bool draco::PropertyTable::Schema::Empty() const
```

AST · строки 118–118

```
118 Возвращает json.GetObjects().empty()
```

<a id="sym-422762"></a>

## draco::PropertyTable::Property::Data::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 130 · prototype

```
bool draco::PropertyTable::Property::Data::operator ==(const Data & other) const
```

Комментарий исходника

```
Methods for comparing two data objects.
```

<a id="sym-422763"></a>

## draco::PropertyTable::Property::Data::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 131 · function

```
bool draco::PropertyTable::Property::Data::operator !=(const Data & other) const
```

AST · строки 131–131

```
131 Возвращает !(*this == other)
```

<a id="sym-422764"></a>

## draco::PropertyTable::Property::Offsets::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 146 · prototype

```
bool draco::PropertyTable::Property::Offsets::operator ==(const Offsets & other) const
```

Комментарий исходника

```
Methods for comparing two offsets.
```

<a id="sym-422765"></a>

## draco::PropertyTable::Property::Offsets::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 147 · function

```
bool draco::PropertyTable::Property::Offsets::operator !=(const Offsets & other) const
```

AST · строки 147–147

```
147 Возвращает !(*this == other)
```

<a id="sym-422766"></a>

## draco::PropertyTable::Property::Property

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 157 · prototype

```
draco::PropertyTable::Property::Property()
```

Комментарий исходника

```
Creates an empty property.
```

<a id="sym-422767"></a>

## draco::PropertyTable::Property::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 160 · prototype

```
bool draco::PropertyTable::Property::operator ==(const Property & other) const
```

Комментарий исходника

```
Methods for comparing two properties.
```

<a id="sym-422768"></a>

## draco::PropertyTable::Property::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 161 · function

```
bool draco::PropertyTable::Property::operator !=(const Property & other) const
```

AST · строки 161–161

```
161 Возвращает !(*this == other)
```

<a id="sym-422769"></a>

## draco::PropertyTable::Property::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 164 · prototype

```
void draco::PropertyTable::Property::Copy(const Property & src)
```

Комментарий исходника

```
Copies all data from |src| property.
```

<a id="sym-422770"></a>

## draco::PropertyTable::Property::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 167 · prototype

```
void draco::PropertyTable::Property::SetName(const std::string & name)
```

Комментарий исходника

```
Name of this property.
```

<a id="sym-422771"></a>

## draco::PropertyTable::Property::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 168 · prototype

```
const std::string & draco::PropertyTable::Property::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422772"></a>

## draco::PropertyTable::Property::GetData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 174 · prototype

```
Data & draco::PropertyTable::Property::GetData()
```

Комментарий исходника

```
Property data stores one table column worth of data. For example, when
the data of type UINT8 is [11, 22] then the property values are 11 and 22
for the first and second table rows. See EXT_structural_metadata glTF
extension documentation for more details.
```

<a id="sym-422773"></a>

## draco::PropertyTable::Property::GetData

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 175 · prototype

```
const Data & draco::PropertyTable::Property::GetData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422774"></a>

## draco::PropertyTable::Property::GetArrayOffsets

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 183 · prototype

```
const Offsets & draco::PropertyTable::Property::GetArrayOffsets() const
```

Комментарий исходника

```
Array offsets are used when property data contains a variable-length
number arrays. For example, when the data is [0, 1, 2, 3, 4] and the
array offsets are [0, 2, 5] for a two-row table, then the property value
arrays are [0, 1] and [2, 3, 4] for the first and second table rows,
respectively. See EXT_structural_metadata glTF extension documentation
for more details.
```

<a id="sym-422775"></a>

## draco::PropertyTable::Property::GetArrayOffsets

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 184 · prototype

```
Offsets & draco::PropertyTable::Property::GetArrayOffsets()
```

Реализация для этой записи пока не установлена.

<a id="sym-422776"></a>

## draco::PropertyTable::Property::GetStringOffsets

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 191 · prototype

```
const Offsets & draco::PropertyTable::Property::GetStringOffsets() const
```

Комментарий исходника

```
String offsets are used when property data contains strings. For example,
when the data is "SeaLand" and the array offsets are [0, 3, 7] for a
two-row table, then the property strings are "Sea"  and "Land" for the
first and second table rows, respectively. See EXT_structural_metadata
glTF extension documentation for more details.
```

<a id="sym-422777"></a>

## draco::PropertyTable::Property::GetStringOffsets

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 192 · prototype

```
Offsets & draco::PropertyTable::Property::GetStringOffsets()
```

Реализация для этой записи пока не установлена.

<a id="sym-422778"></a>

## draco::PropertyTable::PropertyTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 203 · prototype

```
draco::PropertyTable::PropertyTable()
```

Комментарий исходника

```
Creates an empty property table.
```

<a id="sym-422779"></a>

## draco::PropertyTable::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 206 · prototype

```
bool draco::PropertyTable::operator ==(const PropertyTable & other) const
```

Комментарий исходника

```
Methods for comparing two property tables.
```

<a id="sym-422780"></a>

## draco::PropertyTable::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 207 · function

```
bool draco::PropertyTable::operator !=(const PropertyTable & other) const
```

AST · строки 207–209

```
208 Возвращает !(*this == other)
```

<a id="sym-422781"></a>

## draco::PropertyTable::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 212 · prototype

```
void draco::PropertyTable::Copy(const PropertyTable & src)
```

Комментарий исходника

```
Copies all data from |src| property table.
```

<a id="sym-422782"></a>

## draco::PropertyTable::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 215 · prototype

```
void draco::PropertyTable::SetName(const std::string & value)
```

Комментарий исходника

```
Name of this property table.
```

<a id="sym-422783"></a>

## draco::PropertyTable::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 216 · prototype

```
const std::string & draco::PropertyTable::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422784"></a>

## draco::PropertyTable::SetClass

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 219 · prototype

```
void draco::PropertyTable::SetClass(const std::string & value)
```

Комментарий исходника

```
Class of this property table.
```

<a id="sym-422785"></a>

## draco::PropertyTable::GetClass

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 220 · prototype

```
const std::string & draco::PropertyTable::GetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422786"></a>

## draco::PropertyTable::SetCount

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 223 · prototype

```
void draco::PropertyTable::SetCount(int count)
```

Комментарий исходника

```
Number of rows in this property table.
```

<a id="sym-422787"></a>

## draco::PropertyTable::GetCount

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 224 · prototype

```
int draco::PropertyTable::GetCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422788"></a>

## draco::PropertyTable::AddProperty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 227 · prototype

```
int draco::PropertyTable::AddProperty(std::unique_ptr<Property> property)
```

Комментарий исходника

```
Table properties (columns).
```

<a id="sym-422789"></a>

## draco::PropertyTable::NumProperties

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 228 · prototype

```
int draco::PropertyTable::NumProperties() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422790"></a>

## draco::PropertyTable::GetProperty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 229 · prototype

```
const Property & draco::PropertyTable::GetProperty(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422791"></a>

## draco::PropertyTable::GetProperty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 230 · prototype

```
Property & draco::PropertyTable::GetProperty(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422792"></a>

## draco::PropertyTable::RemoveProperty

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/property_table.h, строка 231 · prototype

```
void draco::PropertyTable::RemoveProperty(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422793"></a>

## draco::StructuralMetadata::StructuralMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 33 · prototype

```
draco::StructuralMetadata::StructuralMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-422794"></a>

## draco::StructuralMetadata::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 36 · prototype

```
bool draco::StructuralMetadata::operator ==(const StructuralMetadata & other) const
```

Комментарий исходника

```
Methods for comparing two structural metadata objects.
```

<a id="sym-422795"></a>

## draco::StructuralMetadata::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 37 · function

```
bool draco::StructuralMetadata::operator !=(const StructuralMetadata & other) const
```

AST · строки 37–39

```
38 Возвращает !(*this == other)
```

<a id="sym-422796"></a>

## draco::StructuralMetadata::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 42 · prototype

```
void draco::StructuralMetadata::Copy(const StructuralMetadata & src)
```

Комментарий исходника

```
Copies |src| structural metadata into this object.
```

<a id="sym-422797"></a>

## draco::StructuralMetadata::SetPropertyTableSchema

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 45 · prototype

```
void draco::StructuralMetadata::SetPropertyTableSchema(const PropertyTable::Schema & schema)
```

Комментарий исходника

```
Property table schema.
```

<a id="sym-422798"></a>

## draco::StructuralMetadata::GetPropertyTableSchema

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 46 · prototype

```
const PropertyTable::Schema & draco::StructuralMetadata::GetPropertyTableSchema() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422799"></a>

## draco::StructuralMetadata::AddPropertyTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 49 · prototype

```
int draco::StructuralMetadata::AddPropertyTable(std::unique_ptr<PropertyTable> property_table)
```

Комментарий исходника

```
Property tables.
```

<a id="sym-422800"></a>

## draco::StructuralMetadata::NumPropertyTables

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 50 · prototype

```
int draco::StructuralMetadata::NumPropertyTables() const
```

Реализация для этой записи пока не установлена.

<a id="sym-422801"></a>

## draco::StructuralMetadata::GetPropertyTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 51 · prototype

```
const PropertyTable & draco::StructuralMetadata::GetPropertyTable(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-422802"></a>

## draco::StructuralMetadata::GetPropertyTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 52 · prototype

```
PropertyTable & draco::StructuralMetadata::GetPropertyTable(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422803"></a>

## draco::StructuralMetadata::RemovePropertyTable

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/metadata/structural_metadata.h, строка 53 · prototype

```
void draco::StructuralMetadata::RemovePropertyTable(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-422804"></a>

## draco::PointCloud::PointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 31 · prototype

```
draco::PointCloud::PointCloud()
```

Реализация для этой записи пока не установлена.

<a id="sym-422805"></a>

## draco::PointCloud::~PointCloud

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 32 · prototype

```
draco::PointCloud::~PointCloud()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-422806"></a>

## draco::PointCloud::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 36 · prototype

```
void draco::PointCloud::Copy(const PointCloud & src)
```

Комментарий исходника

```
Copies all data from the |src| point cloud.
```

<a id="sym-422807"></a>

## draco::PointCloud::NumNamedAttributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 40 · prototype

```
int32_t draco::PointCloud::NumNamedAttributes(GeometryAttribute::Type type) const
```

Комментарий исходника

```
Returns the number of named attributes of a given type.
```

<a id="sym-422808"></a>

## draco::PointCloud::GetNamedAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 44 · prototype

```
int32_t draco::PointCloud::GetNamedAttributeId(GeometryAttribute::Type type) const
```

Комментарий исходника

```
Returns attribute id of the first named attribute with a given type or -1
when the attribute is not used by the point cloud.
```

<a id="sym-422809"></a>

## draco::PointCloud::GetNamedAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 47 · prototype

```
int32_t draco::PointCloud::GetNamedAttributeId(GeometryAttribute::Type type,int i) const
```

Комментарий исходника

```
Returns the id of the i-th named attribute of a given type.
```

<a id="sym-422810"></a>

## draco::PointCloud::GetNamedAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 51 · prototype

```
const PointAttribute * draco::PointCloud::GetNamedAttribute(GeometryAttribute::Type type) const
```

Комментарий исходника

```
Returns the first named attribute of a given type or nullptr if the
attribute is not used by the point cloud.
```

<a id="sym-422811"></a>

## draco::PointCloud::GetNamedAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 54 · prototype

```
const PointAttribute * draco::PointCloud::GetNamedAttribute(GeometryAttribute::Type type,int i) const
```

Комментарий исходника

```
Returns the i-th named attribute of a given type.
```

<a id="sym-422812"></a>

## draco::PointCloud::GetNamedAttributeByUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 58 · prototype

```
const PointAttribute * draco::PointCloud::GetNamedAttributeByUniqueId(GeometryAttribute::Type type,uint32_t id) const
```

Комментарий исходника

```
Returns the named attribute of a given unique id.
```

<a id="sym-422813"></a>

## draco::PointCloud::GetAttributeByUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 62 · prototype

```
const PointAttribute * draco::PointCloud::GetAttributeByUniqueId(uint32_t id) const
```

Комментарий исходника

```
Returns the attribute of a given unique id.
```

<a id="sym-422814"></a>

## draco::PointCloud::GetAttributeIdByUniqueId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 63 · prototype

```
int32_t draco::PointCloud::GetAttributeIdByUniqueId(uint32_t unique_id) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 175](symbols-0423.md#sym-422830)

<a id="sym-422815"></a>

## draco::PointCloud::num_attributes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 65 · function

```
int32_t draco::PointCloud::num_attributes() const
```

AST · строки 65–67

```
66 Возвращает static_cast<int32_t>(attributes_.size())
```

<a id="sym-422816"></a>

## draco::PointCloud::attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 68 · function

```
const PointAttribute * draco::PointCloud::attribute(int32_t att_id) const
```

AST · строки 68–72

```
69 Вызывает DRACO_DCHECK_LE(0, att_id)
70 Вызывает DRACO_DCHECK_LT(att_id, static_cast<int32_t>(attributes_.size()))
71 Возвращает attributes_[att_id].get()
```

<a id="sym-422817"></a>

## draco::PointCloud::attribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 76 · function

```
PointAttribute * draco::PointCloud::attribute(int32_t att_id)
```

AST · строки 76–80

```
77 Вызывает DRACO_DCHECK_LE(0, att_id)
78 Вызывает DRACO_DCHECK_LT(att_id, static_cast<int32_t>(attributes_.size()))
79 Возвращает attributes_[att_id].get()
```

<a id="sym-422818"></a>

## draco::PointCloud::AddAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 84 · prototype

```
int draco::PointCloud::AddAttribute(std::unique_ptr<PointAttribute> pa)
```

Комментарий исходника

```
Adds a new attribute to the point cloud.
Returns the attribute id.
```

<a id="sym-422819"></a>

## draco::PointCloud::AddAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 97 · prototype

```
int draco::PointCloud::AddAttribute(const GeometryAttribute & att,bool identity_mapping,AttributeValueIndex::ValueType num_attribute_values)
```

Комментарий исходника

```
Creates and adds a new attribute to the point cloud. The attribute has
properties derived from the provided GeometryAttribute |att|.
If |identity_mapping| is set to true, the attribute will use identity
mapping between point indices and attribute value indices (i.e., each
point has a unique attribute value). If |identity_mapping| is false, the
mapping between point indices and attribute value indices is set to
explicit, and it needs to be initialized manually using the
PointAttribute::SetPointMapEntry() method. |num_attribute_values| can be
used to specify the number of attribute values that are going to be
stored in the newly created attribute. Returns attribute id of the newly
created attribute or -1 in case of failure.
```

<a id="sym-422820"></a>

## draco::PointCloud::CreateAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 103 · prototype

```
std::unique_ptr<PointAttribute> draco::PointCloud::CreateAttribute(const GeometryAttribute & att,bool identity_mapping,AttributeValueIndex::ValueType num_attribute_values) const
```

Комментарий исходника

```
Creates and returns a new attribute or nullptr in case of failure. This
method is similar to AddAttribute(), except that it returns the new
attribute instead of adding it to the point cloud.
```

<a id="sym-422821"></a>

## draco::PointCloud::SetAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 109 · prototype

```
void draco::PointCloud::SetAttribute(int att_id,std::unique_ptr<PointAttribute> pa)
```

Комментарий исходника

```
Assigns an attribute id to a given PointAttribute. If an attribute with
the same attribute id already exists, it is deleted.
```

<a id="sym-422822"></a>

## draco::PointCloud::DeleteAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 113 · prototype

```
void draco::PointCloud::DeleteAttribute(int att_id)
```

Комментарий исходника

```
Deletes an attribute with specified attribute id. Note that this changes
attribute ids of all subsequent attributes.
```

<a id="sym-422823"></a>

## draco::PointCloud::DeduplicateAttributeValues

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 118 · prototype

```
bool draco::PointCloud::DeduplicateAttributeValues()
```

Комментарий исходника

```
Deduplicates all attribute values (all attribute entries with the same
value are merged into a single entry).
```

<a id="sym-422824"></a>

## draco::PointCloud::DeduplicatePointIds

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 124 · prototype

```
void draco::PointCloud::DeduplicatePointIds()
```

Комментарий исходника

```
Removes duplicate point ids (two point ids are duplicate when all of their
attributes are mapped to the same entry ids).
```

<a id="sym-422825"></a>

## draco::PointCloud::ComputeBoundingBox

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 128 · prototype

```
BoundingBox draco::PointCloud::ComputeBoundingBox() const
```

Комментарий исходника

```
Get bounding box.
```

<a id="sym-422826"></a>

## draco::PointCloud::AddMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 131 · function

```
void draco::PointCloud::AddMetadata(std::unique_ptr<GeometryMetadata> metadata)
```

AST · строки 131–133

```
132 Записывает в metadata_ значение std::move(metadata)
```

<a id="sym-422827"></a>

## draco::PointCloud::AddAttributeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 136 · function

```
void draco::PointCloud::AddAttributeMetadata(int32_t att_id,std::unique_ptr<AttributeMetadata> metadata)
```

AST · строки 136–144

```
138 Если (!metadata_)
139   Записывает в metadata_ значение std::unique_ptr<GeometryMetadata>(new GeometryMetadata())
141 Объявляет — const int32_t att_unique_id = attribute(att_id)->unique_id();
142 Вызывает metadata->set_att_unique_id(att_unique_id)
143 Вызывает metadata_->AddAttributeMetadata(std::move(metadata))
```

<a id="sym-422828"></a>

## draco::PointCloud::GetAttributeMetadataByAttributeId

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 146 · function

```
const AttributeMetadata * draco::PointCloud::GetAttributeMetadataByAttributeId(int32_t att_id) const
```

AST · строки 146–153

```
148 Если (metadata_ == nullptr)
149   Возвращает nullptr
151 Объявляет — const uint32_t unique_id = attribute(att_id)->unique_id();
152 Возвращает metadata_->GetAttributeMetadataByUniqueId(unique_id)
```

<a id="sym-422829"></a>

## draco::PointCloud::GetAttributeMetadataByStringEntry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 156 · function

```
const AttributeMetadata * draco::PointCloud::GetAttributeMetadataByStringEntry(const std::string & name,const std::string & value) const
```

AST · строки 156–162

```
158 Если (metadata_ == nullptr)
159   Возвращает nullptr
161 Возвращает metadata_->GetAttributeMetadataByStringEntry(name, value)
```

<a id="sym-422830"></a>

## draco::PointCloud::GetAttributeIdByMetadataEntry

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 165 · function

```
int draco::PointCloud::GetAttributeIdByMetadataEntry(const std::string & name,const std::string & value) const
```

AST · строки 165–176

```
167 Если (metadata_ == nullptr)
168   Возвращает -1
170 Объявляет — const AttributeMetadata *att_metadata = metadata_->GetAttributeMetadataByStringEntry(name, value);
172 Если (!att_metadata)
173   Возвращает -1
175 Возвращает GetAttributeIdByUniqueId(att_metadata->att_unique_id())
```

<a id="sym-422831"></a>

## draco::PointCloud::GetMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 179 · function

```
const GeometryMetadata * draco::PointCloud::GetMetadata() const
```

Возвращает результат metadata_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает metadata_.get()
```

<a id="sym-422832"></a>

## draco::PointCloud::metadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 182 · function

```
GeometryMetadata * draco::PointCloud::metadata()
```

Возвращает результат metadata_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает metadata_.get()
```

<a id="sym-422833"></a>

## draco::PointCloud::num_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 185 · function

```
PointIndex::ValueType draco::PointCloud::num_points() const
```

AST · строки 185–185

```
185 Возвращает num_points_
```

<a id="sym-422834"></a>

## draco::PointCloud::set_num_points

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 190 · function

```
void draco::PointCloud::set_num_points(PointIndex::ValueType num)
```

Выполняет присваивание num_points_ из num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в num_points_ значение num
```

<a id="sym-422835"></a>

## draco::PointCloud::CopyMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 195 · prototype

```
void draco::PointCloud::CopyMetadata(const PointCloud & src)
```

Комментарий исходника

```
Copies metadata from the |src| point cloud.
```

<a id="sym-422836"></a>

## draco::PointCloud::ApplyPointIdDeduplication

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 200 · prototype

```
void draco::PointCloud::ApplyPointIdDeduplication(const IndexTypeVector<PointIndex,PointIndex> & id_map,const std::vector<PointIndex> & unique_point_ids)
```

Комментарий исходника

```
Applies id mapping of deduplicated points (called by DeduplicatePointIds).
```

<a id="sym-422837"></a>

## draco::PointCloudHasher::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud.h, строка 228 · function

```
size_t draco::PointCloudHasher::operator ()(const PointCloud & pc) const
```

AST · строки 228–249

```
229 Объявляет — size_t hash = pc.num_points_;
230 Записывает в hash значение HashCombine(pc.attributes_.size(), hash)
231 Цикл — for (int i = 0; i < GeometryAttribute::NAMED_ATTRIBUTES_COUNT; ++i)
232   Записывает в hash значение HashCombine(pc.named_attribute_index_[i].size(), hash)
233   Цикл — for (int j = 0; j < static_cast<int>(pc.named_attribute_index_[i].size()); ++j)
235     Записывает в hash значение HashCombine(pc.named_attribute_index_[i][j], hash)
239 Цикл — for (int i = 0; i < static_cast<int>(pc.attributes_.size()); ++i)
240   Объявляет — PointAttributeHasher att_hasher;
241   Записывает в hash значение HashCombine(att_hasher(*pc.attributes_[i]), hash)
244 Объявляет — GeometryMetadataHasher metadata_hasher;
245 Если (pc.metadata_)
246   Записывает в hash значение HashCombine(metadata_hasher(*pc.metadata_), hash)
248 Возвращает hash
```

<a id="sym-422838"></a>

## draco::PointCloudBuilder::PointCloudBuilder

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud_builder.h, строка 45 · prototype

```
draco::PointCloudBuilder::PointCloudBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-422839"></a>

## draco::PointCloudBuilder::Start

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud_builder.h, строка 49 · prototype

```
void draco::PointCloudBuilder::Start(PointIndex::ValueType num_points)
```

Комментарий исходника

```
Starts collecting point cloud data.
The behavior of other functions is undefined before this method is called.
```

<a id="sym-422840"></a>

## draco::PointCloudBuilder::AddAttribute

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud_builder.h, строка 51 · prototype

```
int draco::PointCloudBuilder::AddAttribute(GeometryAttribute::Type attribute_type,int8_t num_components,DataType data_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-422841"></a>

## draco::PointCloudBuilder::SetAttributeValueForPoint

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud_builder.h, строка 57 · prototype

```
void draco::PointCloudBuilder::SetAttributeValueForPoint(int att_id,PointIndex point_index,const void * attribute_value)
```

Комментарий исходника

```
Sets attribute value for a specific point.
|attribute_value| must contain data in the format specified by the
AddAttribute method.
```

<a id="sym-422842"></a>

## draco::PointCloudBuilder::SetAttributeValuesForAllPoints

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud_builder.h, строка 65 · prototype

```
void draco::PointCloudBuilder::SetAttributeValuesForAllPoints(int att_id,const void * attribute_values,int stride)
```

Комментарий исходника

```
Sets attribute values for all points. All the values must be stored in the
input |attribute_values| buffer. |stride| can be used to define the byte
offset between two consecutive attribute values. If |stride| is set to 0,
the stride is automatically computed based on the format of the given
attribute.
```

<a id="sym-422843"></a>

## draco::PointCloudBuilder::Finalize

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud_builder.h, строка 77 · prototype

```
std::unique_ptr<PointCloud> draco::PointCloudBuilder::Finalize(bool deduplicate_points)
```

Комментарий исходника

```
Finalizes the PointCloud or returns nullptr on error.
If |deduplicate_points| is set to true, the following happens:
1. Attribute values with duplicate entries are deduplicated.
2. Point ids that are mapped to the same attribute values are
deduplicated.
Therefore, if |deduplicate_points| is true the final PointCloud can have
a different number of point from the value specified in the Start method.
Once this function is called, the builder becomes invalid and cannot be
used until the method Start() is called again.
```

<a id="sym-422844"></a>

## draco::PointCloudBuilder::AddAttributeMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/point_cloud/point_cloud_builder.h, строка 80 · function

```
void draco::PointCloudBuilder::AddAttributeMetadata(int32_t att_id,std::unique_ptr<AttributeMetadata> metadata)
```

AST · строки 80–83

```
82 Вызывает point_cloud_->AddAttributeMetadata(att_id, std::move(metadata))
```

<a id="sym-422845"></a>

## draco::InstanceArray::InstanceArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/instance_array.h, строка 40 · prototype

```
draco::InstanceArray::InstanceArray()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-422846"></a>

## draco::InstanceArray::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/instance_array.h, строка 42 · prototype

```
void draco::InstanceArray::Copy(const InstanceArray & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-422847"></a>

## draco::InstanceArray::AddInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/instance_array.h, строка 46 · prototype

```
Status draco::InstanceArray::AddInstance(const Instance & instance)
```

Комментарий исходника

```
Adds one |instance| into this mesh group instance array where the
|instance.trs| may have optional translation, rotation, and scale set.
```

<a id="sym-422848"></a>

## draco::InstanceArray::NumInstances

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/instance_array.h, строка 49 · function

```
int draco::InstanceArray::NumInstances() const
```

Возвращает результат instances_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает instances_.size()
```

<a id="sym-422849"></a>

## draco::InstanceArray::GetInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/instance_array.h, строка 52 · function

```
const Instance & draco::InstanceArray::GetInstance(int index) const
```

Возвращает результат индексирования instances_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа instances_.

Границы Ctags · строки 52–52

```
52 Возвращает instances_[index]
```

<a id="sym-422850"></a>

## draco::Light::Light

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 32 · prototype

```
draco::Light::Light()
```

Реализация для этой записи пока не установлена.

<a id="sym-422851"></a>

## draco::Light::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 34 · prototype

```
void draco::Light::Copy(const Light & light)
```

Реализация для этой записи пока не установлена.

<a id="sym-422852"></a>

## draco::Light::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 37 · function

```
void draco::Light::SetName(const std::string & name)
```

Выполняет присваивание name_ из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в name_ значение name
```

<a id="sym-422853"></a>

## draco::Light::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 38 · function

```
const std::string & draco::Light::GetName() const
```

Границы Ctags · строки 38–38

```
38 Возвращает name_
```

<a id="sym-422854"></a>

## draco::Light::SetColor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 41 · function

```
void draco::Light::SetColor(const Vector3f & color)
```

Выполняет присваивание color_ из color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в color_ значение color
```

<a id="sym-422855"></a>

## draco::Light::GetColor

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 42 · function

```
const Vector3f & draco::Light::GetColor() const
```

Границы Ctags · строки 42–42

```
42 Возвращает color_
```

<a id="sym-422856"></a>

## draco::Light::SetIntensity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 45 · function

```
void draco::Light::SetIntensity(double intensity)
```

Выполняет присваивание intensity_ из intensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в intensity_ значение intensity
```

<a id="sym-422857"></a>

## draco::Light::GetIntensity

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 46 · function

```
double draco::Light::GetIntensity() const
```

AST · строки 46–46

```
46 Возвращает intensity_
```

<a id="sym-422858"></a>

## draco::Light::SetType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 49 · function

```
void draco::Light::SetType(Type type)
```

Выполняет присваивание type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в type_ значение type
```

<a id="sym-422859"></a>

## draco::Light::GetType

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 50 · function

```
Type draco::Light::GetType() const
```

AST · строки 50–50

```
50 Возвращает type_
```

<a id="sym-422860"></a>

## draco::Light::SetRange

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 53 · function

```
void draco::Light::SetRange(double range)
```

Выполняет присваивание range_ из range. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в range_ значение range
```

<a id="sym-422861"></a>

## draco::Light::GetRange

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 54 · function

```
double draco::Light::GetRange() const
```

AST · строки 54–54

```
54 Возвращает range_
```

<a id="sym-422862"></a>

## draco::Light::SetInnerConeAngle

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 57 · function

```
void draco::Light::SetInnerConeAngle(double angle)
```

Выполняет присваивание inner_cone_angle_ из angle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в inner_cone_angle_ значение angle
```

<a id="sym-422863"></a>

## draco::Light::GetInnerConeAngle

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 58 · function

```
double draco::Light::GetInnerConeAngle() const
```

AST · строки 58–58

```
58 Возвращает inner_cone_angle_
```

<a id="sym-422864"></a>

## draco::Light::SetOuterConeAngle

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 61 · function

```
void draco::Light::SetOuterConeAngle(double angle)
```

Выполняет присваивание outer_cone_angle_ из angle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в outer_cone_angle_ значение angle
```

<a id="sym-422865"></a>

## draco::Light::GetOuterConeAngle

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/light.h, строка 62 · function

```
double draco::Light::GetOuterConeAngle() const
```

AST · строки 62–62

```
62 Возвращает outer_cone_angle_
```

<a id="sym-422866"></a>

## draco::MeshGroup::MaterialsVariantsMapping::MaterialsVariantsMapping

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 37 · prototype

```
draco::MeshGroup::MaterialsVariantsMapping::MaterialsVariantsMapping()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-422867"></a>

## draco::MeshGroup::MaterialsVariantsMapping::MaterialsVariantsMapping

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 38 · function

```
draco::MeshGroup::MaterialsVariantsMapping::MaterialsVariantsMapping(int material,const std::vector<int> & variants)
```

AST · строки 38–39

```
39 Инициализирует — : material(material), variants(variants)
39 Пустое тело функции.
```

<a id="sym-422868"></a>

## draco::MeshGroup::MaterialsVariantsMapping::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 40 · function

```
bool draco::MeshGroup::MaterialsVariantsMapping::operator ==(const MaterialsVariantsMapping & other) const
```

AST · строки 40–48

```
41 Если (material != other.material)
42   Возвращает false
44 Если (variants != other.variants)
45   Возвращает false
47 Возвращает true
```

<a id="sym-422869"></a>

## draco::MeshGroup::MaterialsVariantsMapping::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 49 · function

```
bool draco::MeshGroup::MaterialsVariantsMapping::operator !=(const MaterialsVariantsMapping & other) const
```

AST · строки 49–51

```
50 Возвращает !(*this == other)
```

<a id="sym-422870"></a>

## draco::MeshGroup::MeshInstance::MeshInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 59 · prototype

```
draco::MeshGroup::MeshInstance::MeshInstance()
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-422871"></a>

## draco::MeshGroup::MeshInstance::MeshInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 60 · function

```
draco::MeshGroup::MeshInstance::MeshInstance(MeshIndex mesh_index,int material_index)
```

AST · строки 60–61

```
61 Инициализирует — : MeshInstance(mesh_index, material_index, {})
61 Пустое тело функции.
```

<a id="sym-422872"></a>

## draco::MeshGroup::MeshInstance::MeshInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 62 · function

```
draco::MeshGroup::MeshInstance::MeshInstance(MeshIndex mesh_index,int material_index,const std::vector<MaterialsVariantsMapping> & materials_variants_mappings)
```

AST · строки 62–67

```
65 Инициализирует — : mesh_index(mesh_index), material_index(material_index), materials_variants_mappings(materials_variants_mappings)
67 Пустое тело функции.
```

<a id="sym-422873"></a>

## draco::MeshGroup::MeshInstance::operator ==

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 68 · function

```
bool draco::MeshGroup::MeshInstance::operator ==(const MeshInstance & other) const
```

AST · строки 68–83

```
69 Если (mesh_index != other.mesh_index)
70   Возвращает false
72 Если (material_index != other.material_index)
73   Возвращает false
75 Если (materials_variants_mappings.size() != other.materials_variants_mappings.size())
77   Возвращает false
79 Если (materials_variants_mappings != other.materials_variants_mappings)
80   Возвращает false
82 Возвращает true
```

<a id="sym-422874"></a>

## draco::MeshGroup::MeshInstance::operator !=

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 84 · function

```
bool draco::MeshGroup::MeshInstance::operator !=(const MeshInstance & other) const
```

AST · строки 84–86

```
85 Возвращает !(*this == other)
```

<a id="sym-422875"></a>

## draco::MeshGroup::MeshGroup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 92 · function

```
draco::MeshGroup::MeshGroup()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-422876"></a>

## draco::MeshGroup::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 94 · function

```
void draco::MeshGroup::Copy(const MeshGroup & mg)
```

AST · строки 94–97

```
95 Записывает в name_ значение mg.name_
96 Записывает в mesh_instances_ значение mg.mesh_instances_
```

<a id="sym-422877"></a>

## draco::MeshGroup::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 99 · function

```
const std::string & draco::MeshGroup::GetName() const
```

Границы Ctags · строки 99–99

```
99 Возвращает name_
```

<a id="sym-422878"></a>

## draco::MeshGroup::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 100 · function

```
void draco::MeshGroup::SetName(const std::string & name)
```

Выполняет присваивание name_ из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в name_ значение name
```

<a id="sym-422879"></a>

## draco::MeshGroup::AddMeshInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 102 · function

```
void draco::MeshGroup::AddMeshInstance(const MeshInstance & instance)
```

Передаёт управление mesh_instances_.push_back с аргументами instance. Сам вызов записан как отдельная инструкция.

AST · строки 102–104

```
103 Вызывает mesh_instances_.push_back(instance)
```

<a id="sym-422880"></a>

## draco::MeshGroup::SetMeshInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 106 · function

```
void draco::MeshGroup::SetMeshInstance(int index,const MeshInstance & instance)
```

AST · строки 106–108

```
107 Записывает в mesh_instances_[index] значение instance
```

<a id="sym-422881"></a>

## draco::MeshGroup::GetMeshInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 110 · function

```
const MeshInstance & draco::MeshGroup::GetMeshInstance(int index) const
```

Возвращает результат индексирования mesh_instances_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа mesh_instances_.

Границы Ctags · строки 110–112

```
111 Возвращает mesh_instances_[index]
```

<a id="sym-422882"></a>

## draco::MeshGroup::GetMeshInstance

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 114 · function

```
MeshInstance & draco::MeshGroup::GetMeshInstance(int index)
```

Возвращает результат индексирования mesh_instances_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа mesh_instances_.

Границы Ctags · строки 114–114

```
114 Возвращает mesh_instances_[index]
```

<a id="sym-422883"></a>

## draco::MeshGroup::NumMeshInstances

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 116 · function

```
int draco::MeshGroup::NumMeshInstances() const
```

Возвращает результат mesh_instances_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает mesh_instances_.size()
```

<a id="sym-422884"></a>

## draco::MeshGroup::RemoveMeshInstances

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/mesh_group.h, строка 119 · function

```
void draco::MeshGroup::RemoveMeshInstances(MeshIndex mesh_index)
```

AST · строки 119–128

```
120 Объявляет — int i = 0;
121 Цикл с условием — while (i != mesh_instances_.size())
122   Если (mesh_instances_[i].mesh_index == mesh_index)
123     Вызывает mesh_instances_.erase(mesh_instances_.begin() + i)
124   Иначе
125     Операция — i++
```

<a id="sym-422885"></a>

## draco::Scene::Scene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 44 · function

```
draco::Scene::Scene()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-422886"></a>

## draco::Scene::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 46 · prototype

```
void draco::Scene::Copy(const Scene & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-422887"></a>

## draco::Scene::AddMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 50 · function

```
MeshIndex draco::Scene::AddMesh(std::unique_ptr<Mesh> mesh)
```

AST · строки 50–56

```
51 Если (mesh == nullptr)
52   Возвращает kInvalidMeshIndex
54 Вызывает meshes_.push_back(std::move(mesh))
55 Возвращает MeshIndex(meshes_.size() - 1)
```

<a id="sym-422888"></a>

## draco::Scene::RemoveMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 61 · prototype

```
Status draco::Scene::RemoveMesh(MeshIndex index)
```

Комментарий исходника

```
Removes base mesh and corresponding material at |index|, removes references
to removed base mesh and corresponding materials from mesh groups, and
updates references to remaining base meshes in mesh groups.
```

<a id="sym-422889"></a>

## draco::Scene::NumMeshes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 64 · function

```
int draco::Scene::NumMeshes() const
```

Возвращает результат meshes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает meshes_.size()
```

<a id="sym-422890"></a>

## draco::Scene::GetMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 68 · function

```
Mesh & draco::Scene::GetMesh(MeshIndex index)
```

Границы Ctags · строки 68–68

```
68 Возвращает *meshes_[index]
```

<a id="sym-422891"></a>

## draco::Scene::GetMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 69 · function

```
const Mesh & draco::Scene::GetMesh(MeshIndex index) const
```

Границы Ctags · строки 69–69

```
69 Возвращает *meshes_[index]
```

<a id="sym-422892"></a>

## draco::Scene::AddMeshGroup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 72 · function

```
MeshGroupIndex draco::Scene::AddMeshGroup()
```

AST · строки 72–76

```
73 Объявляет — std::unique_ptr<MeshGroup> mesh(new MeshGroup());
74 Вызывает mesh_groups_.push_back(std::move(mesh))
75 Возвращает MeshGroupIndex(mesh_groups_.size() - 1)
```

<a id="sym-422893"></a>

## draco::Scene::RemoveMeshGroup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 81 · prototype

```
Status draco::Scene::RemoveMeshGroup(MeshGroupIndex index)
```

Комментарий исходника

```
Removes mesh group at |index|, invalidates references to removed mesh group
in scene nodes, and updates references to remaining mesh groups in scene
nodes.
```

<a id="sym-422894"></a>

## draco::Scene::RemoveMaterial

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 86 · prototype

```
Status draco::Scene::RemoveMaterial(int index)
```

Комментарий исходника

```
Removes unused material at |index| and updates references to materials at
indices greater than |index|. Returns error status when |index| is out of
valid range and when material at |index| is used in the scene.
```

<a id="sym-422895"></a>

## draco::Scene::NumMeshGroups

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 89 · function

```
int draco::Scene::NumMeshGroups() const
```

Возвращает результат mesh_groups_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает mesh_groups_.size()
```

<a id="sym-422896"></a>

## draco::Scene::GetMeshGroup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 92 · function

```
MeshGroup * draco::Scene::GetMeshGroup(MeshGroupIndex index)
```

AST · строки 92–94

```
93 Возвращает mesh_groups_[index].get()
```

<a id="sym-422897"></a>

## draco::Scene::GetMeshGroup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 95 · function

```
const MeshGroup * draco::Scene::GetMeshGroup(MeshGroupIndex index) const
```

AST · строки 95–97

```
96 Возвращает mesh_groups_[index].get()
```

<a id="sym-422898"></a>

## draco::Scene::AddNode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 100 · function

```
SceneNodeIndex draco::Scene::AddNode()
```

AST · строки 100–104

```
101 Объявляет — std::unique_ptr<SceneNode> node(new SceneNode());
102 Вызывает nodes_.push_back(std::move(node))
103 Возвращает SceneNodeIndex(nodes_.size() - 1)
```

<a id="sym-422899"></a>

## draco::Scene::NumNodes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 107 · function

```
int draco::Scene::NumNodes() const
```

Возвращает результат nodes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает nodes_.size()
```

<a id="sym-422900"></a>

## draco::Scene::GetNode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 110 · function

```
SceneNode * draco::Scene::GetNode(SceneNodeIndex index)
```

AST · строки 110–110

```
110 Возвращает nodes_[index].get()
```

<a id="sym-422901"></a>

## draco::Scene::GetNode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 111 · function

```
const SceneNode * draco::Scene::GetNode(SceneNodeIndex index) const
```

AST · строки 111–113

```
112 Возвращает nodes_[index].get()
```

<a id="sym-422902"></a>

## draco::Scene::ResizeNodes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 117 · function

```
void draco::Scene::ResizeNodes(int num_nodes)
```

AST · строки 117–123

```
118 Объявляет — const size_t old_num_nodes = nodes_.size();
119 Вызывает nodes_.resize(num_nodes)
120 Цикл — for (SceneNodeIndex i(old_num_nodes); i < num_nodes; ++i)
121   Вызывает nodes_[i].reset(new SceneNode())
```

<a id="sym-422903"></a>

## draco::Scene::NumRootNodes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 126 · function

```
int draco::Scene::NumRootNodes() const
```

Возвращает результат root_node_indices_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает root_node_indices_.size()
```

<a id="sym-422904"></a>

## draco::Scene::GetRootNodeIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 127 · function

```
SceneNodeIndex draco::Scene::GetRootNodeIndex(int i) const
```

Возвращает результат индексирования root_node_indices_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа root_node_indices_.

AST · строки 127–127

```
127 Возвращает root_node_indices_[i]
```

<a id="sym-422905"></a>

## draco::Scene::GetRootNodeIndices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 128 · function

```
const std::vector<SceneNodeIndex> & draco::Scene::GetRootNodeIndices() const
```

Границы Ctags · строки 128–130

```
129 Возвращает root_node_indices_
```

<a id="sym-422906"></a>

## draco::Scene::AddRootNodeIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 131 · function

```
void draco::Scene::AddRootNodeIndex(SceneNodeIndex index)
```

Передаёт управление root_node_indices_.push_back с аргументами index. Сам вызов записан как отдельная инструкция.

AST · строки 131–133

```
132 Вызывает root_node_indices_.push_back(index)
```

<a id="sym-422907"></a>

## draco::Scene::SetRootNodeIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 134 · function

```
void draco::Scene::SetRootNodeIndex(int i,SceneNodeIndex index)
```

AST · строки 134–136

```
135 Записывает в root_node_indices_[i] значение index
```

<a id="sym-422908"></a>

## draco::Scene::RemoveAllRootNodeIndices

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 137 · function

```
void draco::Scene::RemoveAllRootNodeIndices()
```

Передаёт управление root_node_indices_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает root_node_indices_.clear()
```

<a id="sym-422909"></a>

## draco::Scene::GetMaterialLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 139 · function

```
const MaterialLibrary & draco::Scene::GetMaterialLibrary() const
```

Границы Ctags · строки 139–141

```
140 Возвращает material_library_
```

<a id="sym-422910"></a>

## draco::Scene::GetMaterialLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 142 · function

```
MaterialLibrary & draco::Scene::GetMaterialLibrary()
```

Границы Ctags · строки 142–142

```
142 Возвращает material_library_
```

<a id="sym-422911"></a>

## draco::Scene::GetNonMaterialTextureLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 145 · function

```
const TextureLibrary & draco::Scene::GetNonMaterialTextureLibrary() const
```

Границы Ctags · строки 145–147

```
146 Возвращает non_material_texture_library_
```

<a id="sym-422912"></a>

## draco::Scene::GetNonMaterialTextureLibrary

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 148 · function

```
TextureLibrary & draco::Scene::GetNonMaterialTextureLibrary()
```

Границы Ctags · строки 148–150

```
149 Возвращает non_material_texture_library_
```

<a id="sym-422913"></a>

## draco::Scene::GetStructuralMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 153 · function

```
const StructuralMetadata & draco::Scene::GetStructuralMetadata() const
```

Границы Ctags · строки 153–155

```
154 Возвращает structural_metadata_
```

<a id="sym-422914"></a>

## draco::Scene::GetStructuralMetadata

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 156 · function

```
StructuralMetadata & draco::Scene::GetStructuralMetadata()
```

Границы Ctags · строки 156–156

```
156 Возвращает structural_metadata_
```

<a id="sym-422915"></a>

## draco::Scene::AddAnimation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 159 · function

```
AnimationIndex draco::Scene::AddAnimation()
```

AST · строки 159–163

```
160 Объявляет — std::unique_ptr<Animation> animation(new Animation());
161 Вызывает animations_.push_back(std::move(animation))
162 Возвращает AnimationIndex(animations_.size() - 1)
```

<a id="sym-422916"></a>

## draco::Scene::NumAnimations

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 166 · function

```
int draco::Scene::NumAnimations() const
```

Возвращает результат animations_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает animations_.size()
```

<a id="sym-422917"></a>

## draco::Scene::GetAnimation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 169 · function

```
Animation * draco::Scene::GetAnimation(AnimationIndex index)
```

AST · строки 169–171

```
170 Возвращает animations_[index].get()
```

<a id="sym-422918"></a>

## draco::Scene::GetAnimation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 172 · function

```
const Animation * draco::Scene::GetAnimation(AnimationIndex index) const
```

AST · строки 172–174

```
173 Возвращает animations_[index].get()
```

<a id="sym-422919"></a>

## draco::Scene::AddSkin

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 177 · function

```
SkinIndex draco::Scene::AddSkin()
```

AST · строки 177–181

```
178 Объявляет — std::unique_ptr<Skin> skin(new Skin());
179 Вызывает skins_.push_back(std::move(skin))
180 Возвращает SkinIndex(skins_.size() - 1)
```

<a id="sym-422920"></a>

## draco::Scene::NumSkins

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 184 · function

```
int draco::Scene::NumSkins() const
```

Возвращает результат skins_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает skins_.size()
```

<a id="sym-422921"></a>

## draco::Scene::GetSkin

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 187 · function

```
Skin * draco::Scene::GetSkin(SkinIndex index)
```

AST · строки 187–187

```
187 Возвращает skins_[index].get()
```

<a id="sym-422922"></a>

## draco::Scene::GetSkin

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 188 · function

```
const Skin * draco::Scene::GetSkin(SkinIndex index) const
```

AST · строки 188–188

```
188 Возвращает skins_[index].get()
```

<a id="sym-422923"></a>

## draco::Scene::AddLight

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 191 · function

```
LightIndex draco::Scene::AddLight()
```

AST · строки 191–195

```
192 Объявляет — std::unique_ptr<Light> light(new Light());
193 Вызывает lights_.push_back(std::move(light))
194 Возвращает LightIndex(lights_.size() - 1)
```

<a id="sym-422924"></a>

## draco::Scene::NumLights

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 198 · function

```
int draco::Scene::NumLights() const
```

Возвращает результат lights_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает lights_.size()
```

<a id="sym-422925"></a>

## draco::Scene::GetLight

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 201 · function

```
Light * draco::Scene::GetLight(LightIndex index)
```

AST · строки 201–201

```
201 Возвращает lights_[index].get()
```

<a id="sym-422926"></a>

## draco::Scene::GetLight

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 202 · function

```
const Light * draco::Scene::GetLight(LightIndex index) const
```

AST · строки 202–202

```
202 Возвращает lights_[index].get()
```

<a id="sym-422927"></a>

## draco::Scene::AddInstanceArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 207 · function

```
InstanceArrayIndex draco::Scene::AddInstanceArray()
```

AST · строки 207–211

```
208 Объявляет — std::unique_ptr<InstanceArray> array(new InstanceArray());
209 Вызывает instance_arrays_.push_back(std::move(array))
210 Возвращает InstanceArrayIndex(instance_arrays_.size() - 1)
```

<a id="sym-422928"></a>

## draco::Scene::NumInstanceArrays

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 214 · function

```
int draco::Scene::NumInstanceArrays() const
```

Возвращает результат instance_arrays_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает instance_arrays_.size()
```

<a id="sym-422929"></a>

## draco::Scene::GetInstanceArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 217 · function

```
InstanceArray * draco::Scene::GetInstanceArray(InstanceArrayIndex index)
```

AST · строки 217–219

```
218 Возвращает instance_arrays_[index].get()
```

<a id="sym-422930"></a>

## draco::Scene::GetInstanceArray

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene.h, строка 220 · function

```
const InstanceArray * draco::Scene::GetInstanceArray(InstanceArrayIndex index) const
```

AST · строки 220–222

```
221 Возвращает instance_arrays_[index].get()
```

<a id="sym-422931"></a>

## draco::SceneAreEquivalent::operator ()

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_are_equivalent.h, строка 32 · prototype

```
bool draco::SceneAreEquivalent::operator ()(const Scene & scene0,const Scene & scene1)
```

Комментарий исходника

```
Returns true if both scenes are equivalent up to permutation of
the internal order of mesh vertices. This includes all attributes.
```

<a id="sym-422932"></a>

## draco::SceneAreEquivalent::AreEquivalent

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_are_equivalent.h, строка 35 · prototype

```
bool draco::SceneAreEquivalent::AreEquivalent(const Mesh & mesh0,const Mesh & mesh1)
```

Реализация для этой записи пока не установлена.

<a id="sym-422933"></a>

## draco::SceneAreEquivalent::AreEquivalent

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_are_equivalent.h, строка 36 · prototype

```
bool draco::SceneAreEquivalent::AreEquivalent(const SceneNode & node0,const SceneNode & node1)
```

Реализация для этой записи пока не установлена.

<a id="sym-422934"></a>

## draco::DEFINE_NEW_DRACO_INDEX_TYPE

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_indices.h, строка 28 · prototype

```
draco::DEFINE_NEW_DRACO_INDEX_TYPE(uint32_t,MeshIndex)
```

[Одноимённые определения макроса](macros.md#macro-431)

Комментарий исходника

```
Index of a mesh in a scene.
```

<a id="sym-422935"></a>

## draco::kInvalidMeshInstanceIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_indices.h, строка 54 · prototype

```
MeshInstanceIndex draco::kInvalidMeshInstanceIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-422936"></a>

## draco::kInvalidMeshGroupIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_indices.h, строка 56 · prototype

```
MeshGroupIndex draco::kInvalidMeshGroupIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-422937"></a>

## draco::kInvalidSceneNodeIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_indices.h, строка 58 · prototype

```
SceneNodeIndex draco::kInvalidSceneNodeIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-422938"></a>

## draco::kInvalidAnimationIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_indices.h, строка 60 · prototype

```
AnimationIndex draco::kInvalidAnimationIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-422939"></a>

## draco::kInvalidSkinIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_indices.h, строка 62 · prototype

```
SkinIndex draco::kInvalidSkinIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-422940"></a>

## draco::kInvalidLightIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_indices.h, строка 64 · prototype

```
LightIndex draco::kInvalidLightIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-422941"></a>

## draco::kInvalidInstanceArrayIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_indices.h, строка 66 · prototype

```
InstanceArrayIndex draco::kInvalidInstanceArrayIndex(std::numeric_limits<uint32_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-422942"></a>

## draco::SceneNode::SceneNode

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 28 · function

```
draco::SceneNode::SceneNode()
```

AST · строки 28–32

```
29 Инициализирует — : mesh_group_index_(-1), skin_index_(-1), light_index_(-1), instance_array_index_(-1)
32 Пустое тело функции.
```

<a id="sym-422943"></a>

## draco::SceneNode::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 34 · function

```
void draco::SceneNode::Copy(const SceneNode & sn)
```

AST · строки 34–43

```
35 Записывает в name_ значение sn.name_
36 Вызывает trs_matrix_.Copy(sn.trs_matrix_)
37 Записывает в mesh_group_index_ значение sn.mesh_group_index_
38 Записывает в skin_index_ значение sn.skin_index_
39 Записывает в parents_ значение sn.parents_
40 Записывает в children_ значение sn.children_
41 Записывает в light_index_ значение sn.light_index_
42 Записывает в instance_array_index_ значение sn.instance_array_index_
```

<a id="sym-422944"></a>

## draco::SceneNode::SetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 46 · function

```
void draco::SceneNode::SetName(const std::string & name)
```

Выполняет присваивание name_ из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в name_ значение name
```

<a id="sym-422945"></a>

## draco::SceneNode::GetName

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 49 · function

```
const std::string & draco::SceneNode::GetName() const
```

Границы Ctags · строки 49–49

```
49 Возвращает name_
```

<a id="sym-422946"></a>

## draco::SceneNode::SetTrsMatrix

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 52 · function

```
void draco::SceneNode::SetTrsMatrix(const TrsMatrix & trsm)
```

Передаёт управление trs_matrix_.Copy с аргументами trsm. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает trs_matrix_.Copy(trsm)
```

<a id="sym-422947"></a>

## draco::SceneNode::GetTrsMatrix

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 53 · function

```
const TrsMatrix & draco::SceneNode::GetTrsMatrix() const
```

Границы Ctags · строки 53–53

```
53 Возвращает trs_matrix_
```

<a id="sym-422948"></a>

## draco::SceneNode::SetMeshGroupIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 56 · function

```
void draco::SceneNode::SetMeshGroupIndex(MeshGroupIndex index)
```

Выполняет присваивание mesh_group_index_ из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в mesh_group_index_ значение index
```

<a id="sym-422949"></a>

## draco::SceneNode::GetMeshGroupIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 57 · function

```
MeshGroupIndex draco::SceneNode::GetMeshGroupIndex() const
```

AST · строки 57–57

```
57 Возвращает mesh_group_index_
```

<a id="sym-422950"></a>

## draco::SceneNode::SetSkinIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 60 · function

```
void draco::SceneNode::SetSkinIndex(SkinIndex index)
```

Выполняет присваивание skin_index_ из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в skin_index_ значение index
```

<a id="sym-422951"></a>

## draco::SceneNode::GetSkinIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 61 · function

```
SkinIndex draco::SceneNode::GetSkinIndex() const
```

AST · строки 61–61

```
61 Возвращает skin_index_
```

<a id="sym-422952"></a>

## draco::SceneNode::SetLightIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 64 · function

```
void draco::SceneNode::SetLightIndex(LightIndex index)
```

Выполняет присваивание light_index_ из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в light_index_ значение index
```

<a id="sym-422953"></a>

## draco::SceneNode::GetLightIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 65 · function

```
LightIndex draco::SceneNode::GetLightIndex() const
```

AST · строки 65–65

```
65 Возвращает light_index_
```

<a id="sym-422954"></a>

## draco::SceneNode::SetInstanceArrayIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 70 · function

```
void draco::SceneNode::SetInstanceArrayIndex(InstanceArrayIndex index)
```

Выполняет присваивание instance_array_index_ из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–72

```
71 Записывает в instance_array_index_ значение index
```

<a id="sym-422955"></a>

## draco::SceneNode::GetInstanceArrayIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 73 · function

```
InstanceArrayIndex draco::SceneNode::GetInstanceArrayIndex() const
```

AST · строки 73–75

```
74 Возвращает instance_array_index_
```

<a id="sym-422956"></a>

## draco::SceneNode::Parent

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 78 · function

```
SceneNodeIndex draco::SceneNode::Parent(int index) const
```

Возвращает результат индексирования parents_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа parents_.

AST · строки 78–78

```
78 Возвращает parents_[index]
```

<a id="sym-422957"></a>

## draco::SceneNode::Parents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 79 · function

```
const std::vector<SceneNodeIndex> & draco::SceneNode::Parents() const
```

Границы Ctags · строки 79–79

```
79 Возвращает parents_
```

<a id="sym-422958"></a>

## draco::SceneNode::AddParentIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 80 · function

```
void draco::SceneNode::AddParentIndex(SceneNodeIndex index)
```

Передаёт управление parents_.push_back с аргументами index. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает parents_.push_back(index)
```

<a id="sym-422959"></a>

## draco::SceneNode::NumParents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 81 · function

```
int draco::SceneNode::NumParents() const
```

Возвращает результат parents_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает parents_.size()
```

<a id="sym-422960"></a>

## draco::SceneNode::RemoveAllParents

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 82 · function

```
void draco::SceneNode::RemoveAllParents()
```

Передаёт управление parents_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает parents_.clear()
```

<a id="sym-422961"></a>

## draco::SceneNode::Child

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 85 · function

```
SceneNodeIndex draco::SceneNode::Child(int index) const
```

Возвращает результат индексирования children_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа children_.

AST · строки 85–85

```
85 Возвращает children_[index]
```

<a id="sym-422962"></a>

## draco::SceneNode::Children

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 86 · function

```
const std::vector<SceneNodeIndex> & draco::SceneNode::Children() const
```

Границы Ctags · строки 86–86

```
86 Возвращает children_
```

<a id="sym-422963"></a>

## draco::SceneNode::AddChildIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 87 · function

```
void draco::SceneNode::AddChildIndex(SceneNodeIndex index)
```

Передаёт управление children_.push_back с аргументами index. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает children_.push_back(index)
```

<a id="sym-422964"></a>

## draco::SceneNode::NumChildren

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 88 · function

```
int draco::SceneNode::NumChildren() const
```

Возвращает результат children_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает children_.size()
```

<a id="sym-422965"></a>

## draco::SceneNode::RemoveAllChildren

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_node.h, строка 89 · function

```
void draco::SceneNode::RemoveAllChildren()
```

Передаёт управление children_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает children_.clear()
```

<a id="sym-422966"></a>

## draco::SceneUtils::ComputeAllInstances

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 43 · prototype

```
IndexTypeVector<MeshInstanceIndex,MeshInstance> draco::SceneUtils::ComputeAllInstances(const Scene & scene)
```

Комментарий исходника

```
Computes all mesh instances in the |scene|.
```

<a id="sym-422967"></a>

## draco::SceneUtils::ComputeGlobalNodeTransform

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 47 · prototype

```
Eigen::Matrix4d draco::SceneUtils::ComputeGlobalNodeTransform(const Scene & scene,SceneNodeIndex index)
```

Комментарий исходника

```
Computes global transform matrix of a |scene| node given by its |index|.
```

<a id="sym-422968"></a>

## draco::SceneUtils::NumMeshInstances

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 51 · prototype

```
IndexTypeVector<MeshIndex,int> draco::SceneUtils::NumMeshInstances(const Scene & scene)
```

Комментарий исходника

```
Returns a vector of mesh instance counts for all base meshes.
```

<a id="sym-422969"></a>

## draco::SceneUtils::GetMeshInstanceMaterialIndex

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 55 · prototype

```
int draco::SceneUtils::GetMeshInstanceMaterialIndex(const Scene & scene,const MeshInstance & instance)
```

Комментарий исходника

```
Returns the material index of the given |instance| or -1 if the mesh
|instance| has a default material.
```

<a id="sym-422970"></a>

## draco::SceneUtils::NumFacesOnBaseMeshes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 60 · prototype

```
int draco::SceneUtils::NumFacesOnBaseMeshes(const Scene & scene)
```

Комментарий исходника

```
Returns the total number of faces on all base meshes of the scene (not
counting instances).
```

<a id="sym-422971"></a>

## draco::SceneUtils::NumFacesOnInstancedMeshes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 64 · prototype

```
int draco::SceneUtils::NumFacesOnInstancedMeshes(const Scene & scene)
```

Комментарий исходника

```
Returns the total number of faces on all meshes of the scenes, including
all instances of the same mesh.
```

<a id="sym-422972"></a>

## draco::SceneUtils::NumPointsOnBaseMeshes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 68 · prototype

```
int draco::SceneUtils::NumPointsOnBaseMeshes(const Scene & scene)
```

Комментарий исходника

```
Returns the total number of points on all base meshes of the scene (not
counting instances).
```

<a id="sym-422973"></a>

## draco::SceneUtils::NumPointsOnInstancedMeshes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 72 · prototype

```
int draco::SceneUtils::NumPointsOnInstancedMeshes(const Scene & scene)
```

Комментарий исходника

```
Returns the total number of points on all meshes of the scenes, including
all instances of the same mesh.
```

<a id="sym-422974"></a>

## draco::SceneUtils::NumAttEntriesOnBaseMeshes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 76 · prototype

```
int draco::SceneUtils::NumAttEntriesOnBaseMeshes(const Scene & scene,GeometryAttribute::Type att_type)
```

Комментарий исходника

```
Returns the total number of attribute entries on all base meshes of the
scene (not counting instances) for the first attribute of |att_type|.
```

<a id="sym-422975"></a>

## draco::SceneUtils::NumAttEntriesOnInstancedMeshes

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 82 · prototype

```
int draco::SceneUtils::NumAttEntriesOnInstancedMeshes(const Scene & scene,GeometryAttribute::Type att_type)
```

Комментарий исходника

```
Returns the total number of attribute ent on all meshes of the scenes,
including all instances of the same mesh for the first attribute of
|att_type|.
```

<a id="sym-422976"></a>

## draco::SceneUtils::ComputeBoundingBox

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 86 · prototype

```
BoundingBox draco::SceneUtils::ComputeBoundingBox(const Scene & scene)
```

Комментарий исходника

```
Returns the bounding box of the scene.
```

<a id="sym-422977"></a>

## draco::SceneUtils::ComputeMeshInstanceBoundingBox

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 89 · prototype

```
BoundingBox draco::SceneUtils::ComputeMeshInstanceBoundingBox(const Scene & scene,const MeshInstance & instance)
```

Комментарий исходника

```
Returns the bounding box of a mesh instance.
```

<a id="sym-422978"></a>

## draco::SceneUtils::PrintInfo

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 93 · prototype

```
void draco::SceneUtils::PrintInfo(const Scene & input,const Scene & simplified,bool verbose)
```

Комментарий исходника

```
Prints info about input and simplified scenes.
```

<a id="sym-422979"></a>

## draco::SceneUtils::MeshToScene

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 100 · prototype

```
StatusOr<std::unique_ptr<Scene>> draco::SceneUtils::MeshToScene(std::unique_ptr<Mesh> mesh)
```

Комментарий исходника

```
Converts a draco::Mesh into a draco::Scene. If the passed-in `mesh` has
multiple materials, the returned scene will contain multiple meshes, one
for each of the source mesh's materials; if `mesh` has no material, one
will be created for it.
```

<a id="sym-422980"></a>

## draco::SceneUtils::InstantiateMesh

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 106 · prototype

```
StatusOr<std::unique_ptr<Mesh>> draco::SceneUtils::InstantiateMesh(const Scene & scene,const MeshInstance & instance)
```

Комментарий исходника

```
Creates a mesh according to mesh |instance| in |scene|. Error is returned
if there is no corresponding base mesh in the |scene| or the base mesh has
no valid positions.
```

<a id="sym-422981"></a>

## draco::SceneUtils::Cleanup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 121 · prototype

```
void draco::SceneUtils::Cleanup(Scene * scene)
```

Реализация для этой записи пока не установлена.

<a id="sym-422982"></a>

## draco::SceneUtils::Cleanup

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 122 · prototype

```
void draco::SceneUtils::Cleanup(Scene * scene,const CleanupOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-422983"></a>

## draco::SceneUtils::RemoveMeshInstances

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 125 · prototype

```
void draco::SceneUtils::RemoveMeshInstances(const std::vector<MeshInstance> & instances,Scene * scene)
```

Комментарий исходника

```
Removes mesh |instances| from |scene|.
```

<a id="sym-422984"></a>

## draco::SceneUtils::DeduplicateMeshGroups

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 130 · prototype

```
void draco::SceneUtils::DeduplicateMeshGroups(Scene * scene)
```

Комментарий исходника

```
Removes duplicate mesh groups that have the same name and that contain
exactly the same meshes and materials.
```

<a id="sym-422985"></a>

## draco::SceneUtils::SetDracoCompressionOptions

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 135 · prototype

```
void draco::SceneUtils::SetDracoCompressionOptions(const DracoCompressionOptions * options,Scene * scene)
```

Комментарий исходника

```
Enables geometry compression and sets compression |options| to all meshes
in the |scene|. If |options| is nullptr then geometry compression is
disabled for all meshes in the |scene|.
```

<a id="sym-422986"></a>

## draco::SceneUtils::IsDracoCompressionEnabled

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 139 · prototype

```
bool draco::SceneUtils::IsDracoCompressionEnabled(const Scene & scene)
```

Комментарий исходника

```
Returns true if geometry compression is eabled for any of |scene| meshes.
```

<a id="sym-422987"></a>

## draco::SceneUtils::FindLargestBaseMeshTransforms

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/scene_utils.h, строка 144 · prototype

```
IndexTypeVector<MeshIndex,Eigen::Matrix4d> draco::SceneUtils::FindLargestBaseMeshTransforms(const Scene & scene)
```

Реализация для этой записи пока не установлена.

<a id="sym-422988"></a>

## draco::TrsMatrix::TrsMatrix

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 30 · function

```
draco::TrsMatrix::TrsMatrix()
```

AST · строки 30–38

```
31 Инициализирует — : matrix_(Eigen::Matrix4d::Identity()), translation_(0.0, 0.0, 0.0), rotation_(1.0, 0.0, 0.0, 0.0), // (w, x, y, z) scale_(1.0, 1.0, 1.0), matrix_set_(false), translation_set_(false), rotation_set_(false), scale_set_(false)
38 Пустое тело функции.
```

<a id="sym-422989"></a>

## draco::TrsMatrix::Copy

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 40 · prototype

```
void draco::TrsMatrix::Copy(const TrsMatrix & tm)
```

Реализация для этой записи пока не установлена.

<a id="sym-422990"></a>

## draco::TrsMatrix::SetMatrix

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 42 · function

```
void draco::TrsMatrix::SetMatrix(const Eigen::Matrix4d & matrix)
```

AST · строки 42–45

```
43 Записывает в matrix_ значение matrix
44 Записывает в matrix_set_ значение true
```

<a id="sym-422991"></a>

## draco::TrsMatrix::MatrixSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 46 · function

```
bool draco::TrsMatrix::MatrixSet() const
```

AST · строки 46–46

```
46 Возвращает matrix_set_
```

<a id="sym-422992"></a>

## draco::TrsMatrix::Matrix

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 47 · function

```
StatusOr<const Eigen::Matrix4d> draco::TrsMatrix::Matrix() const
```

AST · строки 47–52

```
48 Если (!matrix_set_)
49   Возвращает Status(Status::DRACO_ERROR, "Matrix is not set.")
51 Возвращает matrix_
```

<a id="sym-422993"></a>

## draco::TrsMatrix::SetTranslation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 54 · function

```
void draco::TrsMatrix::SetTranslation(const Eigen::Vector3d & translation)
```

AST · строки 54–57

```
55 Записывает в translation_ значение translation
56 Записывает в translation_set_ значение true
```

<a id="sym-422994"></a>

## draco::TrsMatrix::TranslationSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 58 · function

```
bool draco::TrsMatrix::TranslationSet() const
```

AST · строки 58–58

```
58 Возвращает translation_set_
```

<a id="sym-422995"></a>

## draco::TrsMatrix::Translation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 59 · function

```
StatusOr<const Eigen::Vector3d> draco::TrsMatrix::Translation() const
```

AST · строки 59–64

```
60 Если (!translation_set_)
61   Возвращает Status(Status::DRACO_ERROR, "Translation is not set.")
63 Возвращает translation_
```

<a id="sym-422996"></a>

## draco::TrsMatrix::SetRotation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 66 · function

```
void draco::TrsMatrix::SetRotation(const Eigen::Quaterniond & rotation)
```

AST · строки 66–69

```
67 Записывает в rotation_ значение rotation
68 Записывает в rotation_set_ значение true
```

<a id="sym-422997"></a>

## draco::TrsMatrix::RotationSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 70 · function

```
bool draco::TrsMatrix::RotationSet() const
```

AST · строки 70–70

```
70 Возвращает rotation_set_
```

<a id="sym-422998"></a>

## draco::TrsMatrix::Rotation

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 71 · function

```
StatusOr<const Eigen::Quaterniond> draco::TrsMatrix::Rotation() const
```

AST · строки 71–76

```
72 Если (!rotation_set_)
73   Возвращает Status(Status::DRACO_ERROR, "Rotation is not set.")
75 Возвращает rotation_
```

<a id="sym-422999"></a>

## draco::TrsMatrix::SetScale

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 78 · function

```
void draco::TrsMatrix::SetScale(const Eigen::Vector3d & scale)
```

AST · строки 78–81

```
79 Записывает в scale_ значение scale
80 Записывает в scale_set_ значение true
```

<a id="sym-423000"></a>

## draco::TrsMatrix::ScaleSet

Plugins/Interchange/Runtime/Source/ThirdParty/Draco/include/draco/scene/trs_matrix.h, строка 82 · function

```
bool draco::TrsMatrix::ScaleSet() const
```

AST · строки 82–82

```
82 Возвращает scale_set_
```

