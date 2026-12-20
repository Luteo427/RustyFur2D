# Записи 1814001–1815000

[По модулям](README.md) · [Предыдущий том](symbols-1814.md) · [Следующий том](symbols-1816.md)

<a id="sym-1814001"></a>

## FbxReaderFbx6::ReadLayers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 362 · prototype

```
void FbxReaderFbx6::ReadLayers(FbxIO & pFileObject,FbxTakeInfo * pTakeInfo)
```

Комментарий исходника

```
Read layer information from file
\param pFileObject      File object to read
\param pTakeInfo        Take info to read from
```

<a id="sym-1814002"></a>

## FbxReaderFbx6::ReadTimeWarps

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 369 · prototype

```
void FbxReaderFbx6::ReadTimeWarps(FbxIO & pFileObject,FbxMultiMap & pTimeWarpSet,FbxScene & pScene)
```

Комментарий исходника

```
Read time warps from file
\param pFileObject      File object to read
\param pTimeWarpSet     Time warp set to fill
\param pScene           Scene holding the time warp curves.
```

<a id="sym-1814003"></a>

## FbxReaderFbx6::ReadThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 374 · prototype

```
FbxThumbnail * FbxReaderFbx6::ReadThumbnail()
```

Комментарий исходника

```
Read thumbnail
\return A pointer of thumbnail. Return \c NULL if any error exist
```

<a id="sym-1814004"></a>

## FbxReaderFbx6::TimeShiftNodeAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 383 · prototype

```
bool FbxReaderFbx6::TimeShiftNodeAnimation(FbxScene & pScene,FbxAnimStack & pAnimStack,int pTimeOffsetType,FbxTime pTimeOffset)
```

Комментарий исходника

```
Set time shift for node animation from take information
\param pScene           Scene to read
\param pAnimStack       The animation stack to modify
\param pTimeOffsetType  A value from the FbxTakeInfo::EImportOffsetType enumeration that indicates the time shift offset type
\param pTimeOffset      The time shift offset
\return if time shifting is successful return \c true, otherwise return \c false.
```

<a id="sym-1814005"></a>

## FbxReaderFbx6::ReadCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 394 · prototype

```
void FbxReaderFbx6::ReadCameraSwitcher(FbxScene & pScene)
```

Комментарий исходника

```
Read camera switcher from scene
\param pScene       Scene to read from
```

<a id="sym-1814006"></a>

## FbxReaderFbx6::ReadCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 399 · prototype

```
bool FbxReaderFbx6::ReadCameraSwitcher(FbxCameraSwitcher & pCameraSwitcher)
```

Комментарий исходника

```
Fill camera switcher object with data
\param pCameraSwitcher    Camera switcher to fill
```

<a id="sym-1814007"></a>

## FbxReaderFbx6::ReorderCameraSwitcherIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 404 · prototype

```
void FbxReaderFbx6::ReorderCameraSwitcherIndices(FbxScene & pScene)
```

Комментарий исходника

```
Reorder camera switcher indices in the scene
\param  pScene          Scene to read from
```

<a id="sym-1814008"></a>

## FbxReaderFbx6::ReadGlobalLightSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 415 · prototype

```
void FbxReaderFbx6::ReadGlobalLightSettings(FbxScene & pScene)
```

Комментарий исходника

```
Read global light settings from scene
\param  pScene          Scene to read from
```

<a id="sym-1814009"></a>

## FbxReaderFbx6::ReadGlobalTimeSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 420 · prototype

```
void FbxReaderFbx6::ReadGlobalTimeSettings(FbxScene & pScene)
```

Комментарий исходника

```
Read global time settings from scene
\param  pScene          Scene to read from
```

<a id="sym-1814010"></a>

## FbxReaderFbx6::ReadGlobalCameraSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 425 · prototype

```
void FbxReaderFbx6::ReadGlobalCameraSettings(FbxScene & pScene)
```

Комментарий исходника

```
Read global camera settings from scene
\param  pScene          Scene to read from
```

<a id="sym-1814011"></a>

## FbxReaderFbx6::ReadShadowPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 430 · prototype

```
void FbxReaderFbx6::ReadShadowPlane(FbxScene & pScene)
```

Комментарий исходника

```
Read shadow plane from scene
\param  pScene          Scene to read from
```

<a id="sym-1814012"></a>

## FbxReaderFbx6::ReadAmbientColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 435 · prototype

```
void FbxReaderFbx6::ReadAmbientColor(FbxScene & pScene)
```

Комментарий исходника

```
Read ambient color from scene
\param  pScene          Scene to read from
```

<a id="sym-1814013"></a>

## FbxReaderFbx6::ReadFogOption

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 440 · prototype

```
void FbxReaderFbx6::ReadFogOption(FbxScene & pScene)
```

Комментарий исходника

```
Read fog option from scene
\param  pScene          Scene to read from
```

<a id="sym-1814014"></a>

## FbxReaderFbx6::ReadCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 453 · prototype

```
void FbxReaderFbx6::ReadCharacter(FbxCharacter & pCharacter,int & pInputType,int & pInputIndex)
```

Комментарий исходника

```
Read character information from file
\param pCharacter       Character object to fill
\param pInputType       Unused.
\param pInputIndex      Unused.
```

<a id="sym-1814015"></a>

## FbxReaderFbx6::ReadCharacterLinkGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 459 · prototype

```
void FbxReaderFbx6::ReadCharacterLinkGroup(FbxCharacter & pCharacter,int pCharacterGroupId)
```

Комментарий исходника

```
Read character link group information from file by group id
\param pCharacter           Character object to fill
\param pCharacterGroupId    Group id to read character link
```

<a id="sym-1814016"></a>

## FbxReaderFbx6::ReadCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 465 · prototype

```
void FbxReaderFbx6::ReadCharacterLink(FbxCharacter & pCharacter,int pCharacterNodeId)
```

Комментарий исходника

```
Read character link information from file by node id
\param pCharacter           Character object to fill
\param pCharacterNodeId     Character node id
```

<a id="sym-1814017"></a>

## FbxReaderFbx6::ReadCharacterLinkRotationSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 470 · prototype

```
void FbxReaderFbx6::ReadCharacterLinkRotationSpace(FbxCharacterLink & pCharacterLink)
```

Комментарий исходника

```
Read character link formation in rotation space
\param pCharacterLink       Character link object to fill
```

<a id="sym-1814018"></a>

## FbxReaderFbx6::ReadCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 476 · prototype

```
bool FbxReaderFbx6::ReadCharacterPose(FbxCharacterPose & pCharacterPose)
```

Комментарий исходника

```
Read character pose from file
\param pCharacterPose       Character pose to fill
\return if reading character pose is successful return \c true, otherwise return \c false.
```

<a id="sym-1814019"></a>

## FbxReaderFbx6::ReadPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 489 · prototype

```
bool FbxReaderFbx6::ReadPose(FbxScene & pScene,FbxPose * pPose,bool pAsBindPose)
```

Комментарий исходника

```
Read pose object from scene
\param pScene               Scene to read from
\param pPose                Pose object
\param pAsBindPose          whether to treat the pose as BindPose
\return if reading pose is successful return \c true, otherwise return \c false.
```

<a id="sym-1814020"></a>

## FbxReaderFbx6::ReadMedia

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 496 · prototype

```
bool FbxReaderFbx6::ReadMedia(FbxDocument * pDocument,const char * pEmbeddedMediaDirectory="")
```

Комментарий исходника

```
Read media data from document
\param pDocument                Document to read from
\param pEmbeddedMediaDirectory  the directory path storing the embedded media
\return if reading media is successful return \c true, otherwise return \c false.
```

<a id="sym-1814021"></a>

## FbxReaderFbx6::ReadGlobalSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 502 · prototype

```
bool FbxReaderFbx6::ReadGlobalSettings(FbxGlobalSettings & pGlobalSettings)
```

Комментарий исходника

```
Read global settings from file
\param pGlobalSettings          global settings object to fill
\return if reading global settings is successful return \c true, otherwise return \c false.
```

<a id="sym-1814022"></a>

## FbxReaderFbx6::ReadNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 516 · prototype

```
bool FbxReaderFbx6::ReadNode(FbxNode & pNode,FbxString & pObjectSubType,Fbx6TypeReadReferences & pDocReferences)
```

Комментарий исходника

```
Read node data from file
\param pNode            Node object to fill data
\param pObjectSubType   Subtype of object
\param pDocReferences   External reference
\return if reading node data is successful return \c true, otherwise return \c false.
```

<a id="sym-1814023"></a>

## FbxReaderFbx6::ReadContainer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 522 · prototype

```
bool FbxReaderFbx6::ReadContainer(FbxContainer & pContainer)
```

Комментарий исходника

```
Read properties and flags for fbx container
\param pContainer           container to fill data
\return if reading data to container is successful return \c true, otherwise return \c false.
```

<a id="sym-1814024"></a>

## FbxReaderFbx6::ReadGenericNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 528 · prototype

```
bool FbxReaderFbx6::ReadGenericNode(FbxGenericNode & pNode)
```

Комментарий исходника

```
Read properties and flags for fbx generic node
\param pNode                generic node to fill data
\return if reading data to generic node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814025"></a>

## FbxReaderFbx6::ReadNodeShading

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 534 · prototype

```
bool FbxReaderFbx6::ReadNodeShading(FbxNode & pNode)
```

Комментарий исходника

```
Read shading information of node
\param pNode                fbx node to fill shading information
\return if reading shading information to node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814026"></a>

## FbxReaderFbx6::ReadNodeCullingType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 540 · prototype

```
bool FbxReaderFbx6::ReadNodeCullingType(FbxNode & pNode)
```

Комментарий исходника

```
Read back-face culling type for node
\param pNode                fbx node
\return if reading culling type to node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814027"></a>

## FbxReaderFbx6::ReadNodeTarget

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 546 · prototype

```
bool FbxReaderFbx6::ReadNodeTarget(FbxNode & pNode)
```

Комментарий исходника

```
Read target transform for node
\param pNode                fbx node
\return if reading target transform to node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814028"></a>

## FbxReaderFbx6::ReadNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 555 · prototype

```
bool FbxReaderFbx6::ReadNodeAttribute(FbxNode & pNode,FbxString & pObjectSubType,bool & pCreatedAttribute,Fbx6TypeReadReferences & pDocReferences)
```

Комментарий исходника

```
Read node attribute according to object subtype
\param pNode                fbx node
\param pObjectSubType       object subtype
\param pCreatedAttribute    set to true if attribute exists
\param pDocReferences       external reference to search
\return if reading node attribute is successful return \c true, otherwise return \c false.
```

<a id="sym-1814029"></a>

## FbxReaderFbx6::ReadNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 564 · prototype

```
FbxNodeAttribute * FbxReaderFbx6::ReadNodeAttribute(FbxString & pObjectSubType,FbxString & pObjectName,FbxString & pObjectUniqueId,FbxObject * pReferencedObject)
```

Комментарий исходника

```
Read node attribute according to object subtype
\param pObjectSubType       object subtype
\param pObjectName          object name
\param pObjectUniqueId      unique id of object
\param pReferencedObject    pointer of reference object
\return A pointer of node attribute. Return \c NULL if the attribute does not exist
```

<a id="sym-1814030"></a>

## FbxReaderFbx6::ReadNodeProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 572 · prototype

```
bool FbxReaderFbx6::ReadNodeProperties(FbxNode & pNode,bool pReadNodeAttributeProperties)
```

Комментарий исходника

```
Read node properties , flags and update the 
node pivot and limits according to properties
\param pNode                            FBX node
\param pReadNodeAttributeProperties     whether to 
\return if reading node properties is successful return \c true, otherwise return \c false.
```

<a id="sym-1814031"></a>

## FbxReaderFbx6::ReadLayeredTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 578 · prototype

```
bool FbxReaderFbx6::ReadLayeredTexture(FbxLayeredTexture & pTex)
```

Комментарий исходника

```
Read layered texture from file
\param pTex                             Layered texture to fill
\return if reading layered texture is successful return \c true, otherwise return \c false.
```

<a id="sym-1814032"></a>

## FbxReaderFbx6::ReadGeometryLinks

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 584 · prototype

```
bool FbxReaderFbx6::ReadGeometryLinks(FbxGeometry & pGeometry)
```

Комментарий исходника

```
Read FBX links for geometry
\param pGeometry                        FBX geometry
\return if reading geometry links is successful return \c true, otherwise return \c false.
```

<a id="sym-1814033"></a>

## FbxReaderFbx6::ReadGeometryShapes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 590 · prototype

```
bool FbxReaderFbx6::ReadGeometryShapes(FbxGeometry & pGeometry)
```

Комментарий исходника

```
Read FBX shapes for geometry
\param pGeometry                        FBX geometry
\return if reading geometry shapes is successful return \c true, otherwise return \c false.
```

<a id="sym-1814034"></a>

## FbxReaderFbx6::ReadNull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 596 · prototype

```
bool FbxReaderFbx6::ReadNull(FbxNull & pNull)
```

Комментарий исходника

```
Read the null node from file
\param pNull                            Null node
\return if reading null node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814035"></a>

## FbxReaderFbx6::ReadMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 602 · prototype

```
bool FbxReaderFbx6::ReadMarker(FbxMarker & pMarker)
```

Комментарий исходника

```
Read the marker node from file
\param pMarker                            Marker node
\return if reading marker node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814036"></a>

## FbxReaderFbx6::ReadCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 608 · prototype

```
bool FbxReaderFbx6::ReadCamera(FbxCamera & pCamera)
```

Комментарий исходника

```
Read the camera node from file
\param pCamera                            Camera node
\return if reading camera node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814037"></a>

## FbxReaderFbx6::ReadCameraStereo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 614 · prototype

```
bool FbxReaderFbx6::ReadCameraStereo(FbxCameraStereo & pCameraStereo)
```

Комментарий исходника

```
Read the stereo camera node from file
\param pCameraStereo                            Stereo camera node
\return if reading stereo camera node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814038"></a>

## FbxReaderFbx6::ReadCameraStereoPrecomp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 620 · prototype

```
bool FbxReaderFbx6::ReadCameraStereoPrecomp(FbxCameraStereo & pCameraStereo)
```

Комментарий исходника

```
Read the precomp file from binary file
\param pCameraStereo                            Stereo camera node
\return if reading precomp file is successful return \c true, otherwise return \c false.
```

<a id="sym-1814039"></a>

## FbxReaderFbx6::ReadLight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 626 · prototype

```
bool FbxReaderFbx6::ReadLight(FbxLight & pLight)
```

Комментарий исходника

```
Read the light node from file
\param pLight                            light node
\return if reading light node is successful return \c true, otherwise return \c false.
```

<a id="sym-1814040"></a>

## FbxReaderFbx6::ReadBindingTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 633 · prototype

```
bool FbxReaderFbx6::ReadBindingTable(FbxBindingTable & pTable)
```

Комментарий исходника

```
Read the binding table node from file.
Create all the binding table entries and fill with embedded data
\param pTable                            binding table
\return if reading binding table is successful return \c true, otherwise return \c false.
```

<a id="sym-1814041"></a>

## FbxReaderFbx6::ReadBindingOperator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 639 · prototype

```
bool FbxReaderFbx6::ReadBindingOperator(FbxBindingOperator & pOperator)
```

Комментарий исходника

```
Read the binding operator from file
\param pOperator                         binding operator
\return if reading binding operator is successful return \c true, otherwise return \c false.
```

<a id="sym-1814042"></a>

## FbxReaderFbx6::ReadMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 645 · prototype

```
bool FbxReaderFbx6::ReadMesh(FbxMesh & pMesh)
```

Комментарий исходника

```
Read vertices, polygon indices, edges, layer elements, geometry links and shapes to mesh object
\param pMesh                            fbx mesh
\return if reading mesh object is successful return \c true, otherwise return \c false.
```

<a id="sym-1814043"></a>

## FbxReaderFbx6::ReadMeshSmoothness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 651 · prototype

```
bool FbxReaderFbx6::ReadMeshSmoothness(FbxMesh & pMesh)
```

Комментарий исходника

```
Read mesh smoothness factor from mesh
\param pMesh                            fbx mesh
\return if reading mesh smoothness is successful return \c true, otherwise return \c false.
```

<a id="sym-1814044"></a>

## FbxReaderFbx6::ReadMeshVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 657 · prototype

```
bool FbxReaderFbx6::ReadMeshVertices(FbxMesh & pMesh)
```

Комментарий исходника

```
Read vertices of mesh object
\param pMesh                            fbx mesh
\return if reading mesh vertices is successful return \c true, otherwise return \c false.
```

<a id="sym-1814045"></a>

## FbxReaderFbx6::ReadMeshPolygonIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 663 · prototype

```
bool FbxReaderFbx6::ReadMeshPolygonIndex(FbxMesh & pMesh)
```

Комментарий исходника

```
Read polygon indices of mesh object
\param pMesh                            fbx mesh
\return if reading polygon indices is successful return \c true, otherwise return \c false.
```

<a id="sym-1814046"></a>

## FbxReaderFbx6::ReadMeshEdges

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 669 · prototype

```
bool FbxReaderFbx6::ReadMeshEdges(FbxMesh & pMesh)
```

Комментарий исходника

```
Read edges of mesh object
\param pMesh                            fbx mesh
\return if reading mesh edges is successful return \c true, otherwise return \c false.
```

<a id="sym-1814047"></a>

## FbxReaderFbx6::ReadSubdiv

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 683 · prototype

```
bool FbxReaderFbx6::ReadSubdiv(FbxSubDiv & pSubdiv)
```

Комментарий исходника

```
Read FBX subdiv, base mesh, finest mesh, current subdiv level...
\param pSubdiv                            fbx subdiv
\return if reading subdiv object is successful return \c true, otherwise return \c false.
```

<a id="sym-1814048"></a>

## FbxReaderFbx6::ReadDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 689 · prototype

```
bool FbxReaderFbx6::ReadDocument(FbxDocument & pSubDocument)
```

Комментарий исходника

```
Read properties and flags for fbx document
\param pSubDocument                     fbx document
\return if reading document information is successful return \c true, otherwise return \c false.
```

<a id="sym-1814049"></a>

## FbxReaderFbx6::ReadCollection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 695 · prototype

```
bool FbxReaderFbx6::ReadCollection(FbxCollection & pCollection)
```

Комментарий исходника

```
Read properties and flags for fbx collection
\param pCollection                      fbx collection
\return if reading fbx collection is successful return \c true, otherwise return \c false.
```

<a id="sym-1814050"></a>

## FbxReaderFbx6::ReadSelectionSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 701 · prototype

```
bool FbxReaderFbx6::ReadSelectionSet(FbxSelectionSet & pSelectionSet)
```

Комментарий исходника

```
Read properties and flags for fbx selection set
\param pSelectionSet                    fbx selection set
\return if reading fbx selection set is successful return \c true, otherwise return \c false.
```

<a id="sym-1814051"></a>

## FbxReaderFbx6::ReadSelectionNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 703 · prototype

```
bool FbxReaderFbx6::ReadSelectionNode(FbxSelectionNode & pSelectionNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814052"></a>

## FbxReaderFbx6::ReadNurb

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 709 · prototype

```
bool FbxReaderFbx6::ReadNurb(FbxNurbs & pNurbs)
```

Комментарий исходника

```
Read nurb data including surface types, nurb type, display type, steps, control points and UV.
\param pNurbs                            Nurb object
\return if reading nurb data is successful return \c true, otherwise return \c false.
```

<a id="sym-1814053"></a>

## FbxReaderFbx6::ReadNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 715 · prototype

```
bool FbxReaderFbx6::ReadNurbsSurface(FbxNurbsSurface & pNurbs)
```

Комментарий исходника

```
Read nurb surface data including surface types, surface type, display type, steps, control points and UV vectors.
\param pNurbs                            Nurb surface object
\return if reading nurb surface data is successful return \c true, otherwise return \c false.
```

<a id="sym-1814054"></a>

## FbxReaderFbx6::ReadPatch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 721 · prototype

```
bool FbxReaderFbx6::ReadPatch(FbxPatch & pPatch)
```

Комментарий исходника

```
Read patch data including patch type, dimension, display type, steps, UV cap and control points.
\param pPatch                           Patch object
\return if reading patch data is successful return \c true, otherwise return \c false.
```

<a id="sym-1814055"></a>

## FbxReaderFbx6::ReadPatchType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 727 · prototype

```
int FbxReaderFbx6::ReadPatchType(FbxPatch & pPatch)
```

Комментарий исходника

```
Read patch type in string and return type in enum
\param pPatch                           Patch object
\return patch type in enum
```

<a id="sym-1814056"></a>

## FbxReaderFbx6::ReadNurbsCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 734 · prototype

```
bool FbxReaderFbx6::ReadNurbsCurve(FbxNurbsCurve & pNurbsCurve)
```

Комментарий исходника

```
Read nurb curve data including types, dimension, rational-ness, control points and knots.
\param pNurbsCurve                      Nurb curve
\return if reading nurb curve data is successful return \c true, otherwise return \c false.
```

<a id="sym-1814057"></a>

## FbxReaderFbx6::ReadTrimNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 739 · prototype

```
bool FbxReaderFbx6::ReadTrimNurbsSurface(FbxTrimNurbsSurface & pNurbs)
```

Комментарий исходника

```
Read trim Nurb surface objects with properties
\param pNurbs                            Trim nurb surface                * \return if reading trim nurb surface is successful return \c true, otherwise return \c false.
```

<a id="sym-1814058"></a>

## FbxReaderFbx6::ReadBoundary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 745 · prototype

```
bool FbxReaderFbx6::ReadBoundary(FbxBoundary & pBoundary)
```

Комментарий исходника

```
Read properties and flags of fbx boundary
\param pBoundary                        Fbx boundary object
\return if reading fbx boundary is successful return \c true, otherwise return \c false.
```

<a id="sym-1814059"></a>

## FbxReaderFbx6::ReadShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 752 · prototype

```
bool FbxReaderFbx6::ReadShape(FbxShape & pShape,FbxGeometry & pGeometry)
```

Комментарий исходника

```
Read shape object properties from file
\param pShape                           Fbx Shape
\param pGeometry                        Geometry contains the shape
\return if reading shape object properties is successful return \c true, otherwise return \c false.
```

<a id="sym-1814060"></a>

## FbxReaderFbx6::ReadImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 758 · prototype

```
bool FbxReaderFbx6::ReadImplementation(FbxImplementation & pImplementation)
```

Комментарий исходника

```
Read properties and flags of fbx implementation
\param pImplementation                  Fbx implementation
\return if reading fbx implementation is successful return \c true, otherwise return \c false.
```

<a id="sym-1814061"></a>

## FbxReaderFbx6::ReadFileTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 764 · prototype

```
bool FbxReaderFbx6::ReadFileTexture(FbxFileTexture & pTexture)
```

Комментарий исходника

```
Read texture object data including name, UV transform, alpha and cropping.
\param pTexture                         Fbx texture object
\return if reading texture object is successful return \c true, otherwise return \c false.
```

<a id="sym-1814062"></a>

## FbxReaderFbx6::ReadSurfaceMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 772 · prototype

```
FbxSurfaceMaterial * FbxReaderFbx6::ReadSurfaceMaterial(const char * pName,const char * pMaterialType,FbxSurfaceMaterial * pReferencedMaterial)
```

Комментарий исходника

```
Read surface material from file
\param pName                Material Name
\param pMaterialType        Material type
\param pReferencedMaterial  Reference material to clone from if it is not \c NULL
\return A pointer of read surface material
```

<a id="sym-1814063"></a>

## FbxReaderFbx6::ReadVideo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 778 · prototype

```
bool FbxReaderFbx6::ReadVideo(FbxVideo & pVideo)
```

Комментарий исходника

```
Read video object from file
\param pVideo               Fbx video object
\return if reading video object is successful return \c true, otherwise return \c false.
```

<a id="sym-1814064"></a>

## FbxReaderFbx6::ReadThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 784 · prototype

```
bool FbxReaderFbx6::ReadThumbnail(FbxThumbnail & pThumbnail)
```

Комментарий исходника

```
Read thumbnail object from file
\param pThumbnail           Fbx thumbnail
\return if reading thumbnail is successful return \c true, otherwise return \c false.
```

<a id="sym-1814065"></a>

## FbxReaderFbx6::ReadLayerElements

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 797 · prototype

```
bool FbxReaderFbx6::ReadLayerElements(FbxGeometry & pGeometry)
```

Комментарий исходника

```
Read all layer elements for geometry
\param pGeometry                geometry to fill
\return if reading all layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814066"></a>

## FbxReaderFbx6::ReadLayerElementsMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 804 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsMaterial(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsMaterial)
```

Комментарий исходника

```
Read material layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsMaterial        material layer element array
\return if reading material layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814067"></a>

## FbxReaderFbx6::ReadLayerElementsNormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 811 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsNormal(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsNormal)
```

Комментарий исходника

```
Read normal layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsNormal          normal layer element array
\return if reading normal layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814068"></a>

## FbxReaderFbx6::ReadLayerElementsTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 818 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsTangent(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsTangent)
```

Комментарий исходника

```
Read Tangent layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsTangent          Tangent layer element array
\return if reading Tangent layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814069"></a>

## FbxReaderFbx6::ReadLayerElementsBinormal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 825 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsBinormal(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsBinormal)
```

Комментарий исходника

```
Read Binormal layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsBinormal          Binormal layer element array
\return if reading Binormal layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814070"></a>

## FbxReaderFbx6::ReadLayerElementsVertexColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 832 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsVertexColor(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsVertexColor)
```

Комментарий исходника

```
Read vertex color layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsVertexColor     vertex color layer element array
\return if reading vertex color layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814071"></a>

## FbxReaderFbx6::ReadLayerElementsTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 840 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsTexture(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsTexture,FbxLayerElement::EType pTextureType)
```

Комментарий исходника

```
Read texture layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsTexture         texture layer element array
\param pTextureType             the type of elements to read
\return if reading texture layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814072"></a>

## FbxReaderFbx6::ReadLayerElementsChannelUV

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 848 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsChannelUV(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsUV,FbxLayerElement::EType pTextureType)
```

Комментарий исходника

```
Read UV layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsUV              UV layer element array
\param pTextureType             the type of elements to read
\return if reading UV layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814073"></a>

## FbxReaderFbx6::ReadLayerElementsPolygonGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 855 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsPolygonGroup(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsPolygonGroup)
```

Комментарий исходника

```
Read polygon group layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsPolygonGroup    polygon group layer element array
\return if reading polygon group layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814074"></a>

## FbxReaderFbx6::ReadLayerElementsSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 862 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsSmoothing(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsSmoothing)
```

Комментарий исходника

```
Read smoothing layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsSmoothing       Smoothing group layer element array
\return if reading smoothing layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814075"></a>

## FbxReaderFbx6::ReadLayerElementsUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 869 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsUserData(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsUserData)
```

Комментарий исходника

```
Read user data layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsUserData        User data layer element array
\return if reading user data layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814076"></a>

## FbxReaderFbx6::ReadLayerElementsVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 876 · prototype

```
bool FbxReaderFbx6::ReadLayerElementsVisibility(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsVisibility)
```

Комментарий исходника

```
Read visibility layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsVisibility      visibility layer element array
\return if reading visibility layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814077"></a>

## FbxReaderFbx6::ReadLayerElementEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 883 · prototype

```
bool FbxReaderFbx6::ReadLayerElementEdgeCrease(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsEdgeCrease)
```

Комментарий исходника

```
Read edge crease layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsEdgeCrease      edge crease layer element array
\return if reading edge crease layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814078"></a>

## FbxReaderFbx6::ReadLayerElementVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 890 · prototype

```
bool FbxReaderFbx6::ReadLayerElementVertexCrease(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsVertexCrease)
```

Комментарий исходника

```
Read vertex crease layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsVertexCrease    vertex crease layer element array
\return if reading vertex crease layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814079"></a>

## FbxReaderFbx6::ReadLayerElementHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 897 · prototype

```
bool FbxReaderFbx6::ReadLayerElementHole(FbxGeometry * pGeometry,FbxArray<FbxLayerElement * > & pElementsHole)
```

Комментарий исходника

```
Read hole layer elements for geometry
\param pGeometry                geometry to fill
\param pElementsHole            hole layer element array
\return if reading hole layer elements is successful return \c true, otherwise return \c false.
```

<a id="sym-1814080"></a>

## FbxReaderFbx6::ReadGeometryWeightedMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 909 · prototype

```
bool FbxReaderFbx6::ReadGeometryWeightedMap(FbxGeometryWeightedMap & pGeometryWeightedMap)
```

Комментарий исходника

```
Read geometry weight map from file
\param pGeometryWeightedMap     geometry weighted
\return if reading geometry weight map is successful return \c true, otherwise return \c false.
```

<a id="sym-1814081"></a>

## FbxReaderFbx6::ReadLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 921 · prototype

```
bool FbxReaderFbx6::ReadLink(FbxCluster & pLink)
```

Комментарий исходника

```
Read link object from file
\param pLink            fbx link object
\return if reading link object is successful return \c true, otherwise return \c false.
```

<a id="sym-1814082"></a>

## FbxReaderFbx6::ReadSkin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 927 · prototype

```
bool FbxReaderFbx6::ReadSkin(FbxSkin & pSkin)
```

Комментарий исходника

```
Read SDK skin from file
\param pSkin            SDK skin object
\return if reading skin object is successful return \c true, otherwise return \c false.
```

<a id="sym-1814083"></a>

## FbxReaderFbx6::ReadVertexCacheDeformer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 933 · prototype

```
bool FbxReaderFbx6::ReadVertexCacheDeformer(FbxVertexCacheDeformer & pDeformer)
```

Комментарий исходника

```
Read properties and flags for vertex cache deformer from file
\param pDeformer            fbx vertex cache deformer
\return if reading vertex cache deformer is successful return \c true, otherwise return \c false.
```

<a id="sym-1814084"></a>

## FbxReaderFbx6::ReadCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 939 · prototype

```
bool FbxReaderFbx6::ReadCluster(FbxCluster & pCluster)
```

Комментарий исходника

```
Read cluster object data from file
\param pCluster            fbx cluster object
\return if reading cluster object is successful return \c true, otherwise return \c false.
```

<a id="sym-1814085"></a>

## FbxReaderFbx6::ReadConstraint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 945 · prototype

```
bool FbxReaderFbx6::ReadConstraint(FbxConstraint & pPosition)
```

Комментарий исходника

```
Read constraint object from file
\param pPosition            fbx constraint object
\return if reading constraint object is successful return \c true, otherwise return \c false.
```

<a id="sym-1814086"></a>

## FbxReaderFbx6::ReadCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 954 · prototype

```
bool FbxReaderFbx6::ReadCache(FbxCache & pCache)
```

[Одноимённые определения макроса](macros.md#macro-1756)

Комментарий исходника

```
Read fbx cache file
\param pCache       fbx cache
\return if reading cache data is successful return \c true, otherwise return \c false.
```

<a id="sym-1814087"></a>

## FbxReaderFbx6::ResolveCameraBackgrounds

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 967 · prototype

```
bool FbxReaderFbx6::ResolveCameraBackgrounds(FbxScene & pScene)
```

Комментарий исходника

```
Make sure the Camera's background textures are properly connected
\param pScene			fbx scene
\remarks This function only applies when it detects older file versions in 
which the background texture is connected directly to the object instead of
the corresponding property.
```

<a id="sym-1814088"></a>

## FbxReaderFbx6::RemoveDuplicateTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 972 · prototype

```
void FbxReaderFbx6::RemoveDuplicateTextures(FbxScene & pScene)
```

Комментарий исходника

```
Remove duplicate textures in the same scene
\param pScene           fbx scene
```

<a id="sym-1814089"></a>

## FbxReaderFbx6::ReplaceTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 980 · prototype

```
void FbxReaderFbx6::ReplaceTextures(FbxArray<FbxTexture * > const & pTextureDuplicate,FbxArray<FbxTexture * > const & pTextureReplacement,FbxGeometry * pGeometry,FbxLayerElement::EType pTextureType)
```

Комментарий исходника

```
Replace textures in the geometry
\param pTextureDuplicate    texture array
\param pTextureReplacement  texture array to replace
\param pGeometry            geometry owns these textures
\param pTextureType         layer element type
```

<a id="sym-1814090"></a>

## FbxReaderFbx6::RemoveDuplicateMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 987 · prototype

```
void FbxReaderFbx6::RemoveDuplicateMaterials(FbxScene & pScene)
```

Комментарий исходника

```
Remove duplicated materials in the same scene
\param pScene       FBX scene
```

<a id="sym-1814091"></a>

## FbxReaderFbx6::ConvertCameraName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 993 · prototype

```
FbxString FbxReaderFbx6::ConvertCameraName(FbxString pCameraName)
```

Комментарий исходника

```
convert camera name for naming convention
\param pCameraName  original camera name
\return new name for the camera
```

<a id="sym-1814092"></a>

## FbxReaderFbx6::FindString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1000 · prototype

```
int FbxReaderFbx6::FindString(const char * pString,FbxArray<FbxString * > & pStringArray)
```

Комментарий исходника

```
Search string in a string array
\param pString      the string to search
\param pStringArray string array
\return return the index of the array if the string is found, otherwise return \c -1
```

<a id="sym-1814093"></a>

## FbxReaderFbx6::ReadPassword

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1006 · prototype

```
bool FbxReaderFbx6::ReadPassword(FbxString pPassword)
```

Комментарий исходника

```
Read password from string
\param pPassword        password in string
\return if the password is valid return \c true, otherwise return \c false
```

<a id="sym-1814094"></a>

## FbxReaderFbx6::PublishProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1011 · prototype

```
void FbxReaderFbx6::PublishProperties(FbxObject & pObject)
```

Комментарий исходника

```
Publish properties
\param pObject      fbx object
```

<a id="sym-1814095"></a>

## FbxReaderFbx6::ReadProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1018 · prototype

```
bool FbxReaderFbx6::ReadProperties(FbxObject * pFbxObject,FbxIO * pFbxFileObject,bool pReadNodeAttributeProperties=true)
```

Комментарий исходника

```
Read properties for fbx object from file object
\param pFbxObject                   fbx object
\param pFbxFileObject               fbx file object
\param pReadNodeAttributeProperties whether to read properties for node attributes
```

<a id="sym-1814096"></a>

## FbxReaderFbx6::ReadPropertiesAndFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1027 · prototype

```
bool FbxReaderFbx6::ReadPropertiesAndFlags(FbxObject * pFbxObject,FbxIO * pFbxFileObject,bool pReadNodeAttributeProperties=true)
```

Комментарий исходника

```
Read properties and flags for fbx object from file object
\param pFbxObject                   fbx object
\param pFbxFileObject               fbx file object
\param pReadNodeAttributeProperties whether to read properties for node attributes
\return if reading properties and flags is successful return \c true, otherwise return \c false.
```

<a id="sym-1814097"></a>

## FbxReaderFbx6::ReadFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1034 · prototype

```
bool FbxReaderFbx6::ReadFlags(FbxObject * pFbxObject,FbxIO * pFbxFileObject)
```

Комментарий исходника

```
Read flags for fbx object from file object
\param pFbxObject               object to set flags
\param pFbxFileObject           file to read
\return if reading flags is successful return \c true, otherwise return \c false.
```

<a id="sym-1814098"></a>

## FbxReaderFbx6::RebuildTrimRegions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1039 · prototype

```
void FbxReaderFbx6::RebuildTrimRegions(FbxScene & pScene) const
```

Комментарий исходника

```
Rebuild trim regions indices from the boundary connections
\param pScene           Fbx scene
```

<a id="sym-1814099"></a>

## FbxReaderFbx6::SetSubdivision

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1044 · prototype

```
void FbxReaderFbx6::SetSubdivision(FbxScene & pScene) const
```

Комментарий исходника

```
Rebuild subdivision object from subdiv-mesh connections
\param pScene           Fbx scene
```

<a id="sym-1814100"></a>

## FbxReaderFbx6::ConvertShapeDeformProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1049 · prototype

```
void FbxReaderFbx6::ConvertShapeDeformProperty(FbxScene & pScene) const
```

Комментарий исходника

```
Convert shape deform property to DeformPercent property of FbxBlendShapeChannel
\param pScene           Fbx scene
```

<a id="sym-1814101"></a>

## FbxReaderFbx6::RebuildLayeredTextureAlphas

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1054 · prototype

```
void FbxReaderFbx6::RebuildLayeredTextureAlphas(FbxScene & pScene) const
```

Комментарий исходника

```
Rebuild layered texture alphas from sub texture connections.
\param pScene           Fbx scene
```

<a id="sym-1814102"></a>

## FbxReaderFbx6::ReadOptionsInMainSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1057 · prototype

```
void FbxReaderFbx6::ReadOptionsInMainSection()
```

Комментарий исходника

```
---------------- in progress -------------------------------
```

<a id="sym-1814103"></a>

## FbxReaderFbx6::ReadTakeOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1058 · prototype

```
void FbxReaderFbx6::ReadTakeOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814104"></a>

## FbxReaderFbx6::ReadOptionsInExtensionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1059 · prototype

```
bool FbxReaderFbx6::ReadOptionsInExtensionSection(int & pSectionIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814105"></a>

## FbxReaderFbx6::WriteOptionsInExtensionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1060 · prototype

```
bool FbxReaderFbx6::WriteOptionsInExtensionSection(bool pOverwriteLastExtensionSection=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814106"></a>

## FbxReaderFbx6::ReadGlobalSettingsInMainSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1066 · prototype

```
void FbxReaderFbx6::ReadGlobalSettingsInMainSection()
```

Комментарий исходника

```
Read global settings, axis system, system unit from main section of file
```

<a id="sym-1814107"></a>

## FbxReaderFbx6::ReadDefinitionSectionForStats

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1071 · prototype

```
void FbxReaderFbx6::ReadDefinitionSectionForStats()
```

Комментарий исходника

```
Read statistic data from definition section
```

<a id="sym-1814108"></a>

## FbxReaderFbx6::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx6.h, строка 1076 · function

```
FbxReaderFbx6 & FbxReaderFbx6::operator =(FbxReaderFbx6 const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1076–1076

```
1076 Возвращает *this
```

<a id="sym-1814109"></a>

## FbxReaderFbx7::FbxReaderFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 45 · prototype

```
FbxReaderFbx7::FbxReaderFbx7(FbxManager & pManager,FbxImporter & pImporter,int pID,FbxStatus & pStatus)
```

Комментарий исходника

```
Constructor
\param pManager        the FbxManager Object
\param pImporter       the FbxImporter to import the SDK objects
\param pID             id for current reader
\param pStatus         the FbxStatus object to hold error codes
```

<a id="sym-1814110"></a>

## FbxReaderFbx7::~FbxReaderFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 50 · prototype

```
FbxReaderFbx7::~FbxReaderFbx7()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1814111"></a>

## FbxReaderFbx7::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 57 · prototype

```
bool FbxReaderFbx7::FileOpen(char * pFileName,EFileOpenSpecialFlags pFlags)
```

Комментарий исходника

```
Open file with certain EFileOpenSpecialFlags
\param pFileName     name of the File to open
\param pFlags        the EFileOpenSpecialFlags to open with
\return if the file is open successfully return true, otherwise return false
```

<a id="sym-1814112"></a>

## FbxReaderFbx7::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 63 · prototype

```
bool FbxReaderFbx7::FileOpen(char * pFileName)
```

Комментарий исходника

```
Open file with default flag
\param pFileName     name of the File to open
\return if the file is open successfully return \c true, otherwise return \c false
```

<a id="sym-1814113"></a>

## FbxReaderFbx7::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 67 · prototype

```
bool FbxReaderFbx7::FileOpen(FbxFile * pFile)
```

Комментарий исходника

```
Open file with default flag
```

<a id="sym-1814114"></a>

## FbxReaderFbx7::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 71 · prototype

```
bool FbxReaderFbx7::FileOpen(FbxStream * pStream,void * pStreamData)
```

Комментарий исходника

```
Open file from stream
```

<a id="sym-1814115"></a>

## FbxReaderFbx7::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 76 · prototype

```
bool FbxReaderFbx7::FileClose()
```

Комментарий исходника

```
Close the file stream
\return if the file is closed successfully return \c true, otherwise return \c false
```

<a id="sym-1814116"></a>

## FbxReaderFbx7::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 81 · prototype

```
bool FbxReaderFbx7::IsFileOpen()
```

Комментарий исходника

```
Check whether the file stream is open.
\return if the file stream is open return \c true, otherwise return \c false.
```

<a id="sym-1814117"></a>

## FbxReaderFbx7::GetImportMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 86 · prototype

```
EImportMode FbxReaderFbx7::GetImportMode()
```

Комментарий исходника

```
Get current Import mode
```

<a id="sym-1814118"></a>

## FbxReaderFbx7::GetVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 93 · prototype

```
void FbxReaderFbx7::GetVersion(int & pMajor,int & pMinor,int & pRevision)
```

Комментарий исходника

```
Get file version
\param pMajor       Major version
\param pMinor       Minor version
\param pRevision    Revision version
```

<a id="sym-1814119"></a>

## FbxReaderFbx7::GetAxisInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 100 · prototype

```
bool FbxReaderFbx7::GetAxisInfo(FbxAxisSystem * pAxisSystem,FbxSystemUnit * pSystemUnits)
```

Комментарий исходника

```
Get axis system information from file
\param pAxisSystem      axis system in file
\param pSystemUnits     system unit in file
\return if either pAxisSystem or pSystemUnits is \c NULL return \c false, otherwise return \c true.
```

<a id="sym-1814120"></a>

## FbxReaderFbx7::GetFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 108 · prototype

```
bool FbxReaderFbx7::GetFrameRate(FbxTime::EMode & pTimeMode)
```

Комментарий исходника

```
Get FBX file time mode read from GlobalSettings in FBX 6.n and FBX 7.n
\param pTimeMode  ref to a FbxTime::EMode enum	
\return     \c true on success, \c false otherwise.
\remarks    This function must be called after FbxImporter::Initialize().
            Can be used for statistics (via GlobalSettings) before loading the whole scene from the file.
```

<a id="sym-1814121"></a>

## FbxReaderFbx7::GetStatistics

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 114 · prototype

```
bool FbxReaderFbx7::GetStatistics(FbxStatistics * pStats)
```

Комментарий исходника

```
Get the statistics from file
\param pStats statistics in file
\return if fetching statistics is successfully return \c true, otherwise return \c false.
```

<a id="sym-1814122"></a>

## FbxReaderFbx7::GetReadOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 120 · prototype

```
bool FbxReaderFbx7::GetReadOptions(bool pParseFileAsNeeded=true)
```

Комментарий исходника

```
Get the file stream options
\param pParseFileAsNeeded       Whether to parse file as read options
\return true on success, otherwise return false.
```

<a id="sym-1814123"></a>

## FbxReaderFbx7::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 126 · prototype

```
bool FbxReaderFbx7::Read(FbxDocument * pDocument)
```

Комментарий исходника

```
Read file with stream options
\param pDocument        FbxDocument to store the file data
\return if fetching statistics is successful return \c true, otherwise return \c false.
```

<a id="sym-1814124"></a>

## FbxReaderFbx7::PluginReadParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 135 · prototype

```
void FbxReaderFbx7::PluginReadParameters(FbxObject & pParams)
```

Комментарий исходника

```
Reads extension plug-ins name, version and parameters, so that we can remember if a plug-in was used during export.
This is especially useful for extension plug-ins that modify the scene and also to warn users during import if an
extension plug-in was used that could be missing.
\param pParams The parameters of the extension plug-in. The properties of the objects are used
as the parameters of the extension plug-in.
```

<a id="sym-1814125"></a>

## FbxReaderFbx7::GetReadOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 143 · prototype

```
bool FbxReaderFbx7::GetReadOptions(FbxIO * pFbx,bool pParseFileAsNeeded=true)
```

Комментарий исходника

```
Get the file options
\param pFbx                     file object to read options
\param pParseFileAsNeeded       Whether to parse file as read options
\return true on success, otherwise return false.
```

<a id="sym-1814126"></a>

## FbxReaderFbx7::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 150 · prototype

```
bool FbxReaderFbx7::Read(FbxDocument * pDocument,FbxIO * pFbx)
```

Комментарий исходника

```
Read file with stream options
\param pDocument        FbxDocument to store the file data
\param pFbx             file object to read from
\return if reading the file is successful return \c true, otherwise return \c false.
```

<a id="sym-1814127"></a>

## FbxReaderFbx7::GetSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 155 · prototype

```
FbxDocumentInfo * FbxReaderFbx7::GetSceneInfo()
```

Комментарий исходника

```
Returns the scene info from the file.
\return The pointer to file scene info defined by this reader.
```

<a id="sym-1814128"></a>

## FbxReaderFbx7::GetTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 160 · prototype

```
FbxArray<FbxTakeInfo * > * FbxReaderFbx7::GetTakeInfo()
```

Комментарий исходника

```
Returns the pointer to the list of TakeInfo from the file.
\return NULL
```

<a id="sym-1814129"></a>

## FbxReaderFbx7::SetProgressHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 165 · prototype

```
void FbxReaderFbx7::SetProgressHandler(FbxProgress * pProgress)
```

Комментарий исходника

```
Pass a progress handler to the reader
\param pProgress     FbxProgress to store the progress information.
```

<a id="sym-1814130"></a>

## FbxReaderFbx7::SetEmbeddingExtractionFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 167 · prototype

```
void FbxReaderFbx7::SetEmbeddingExtractionFolder(const char * pExtractFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814131"></a>

## FbxReaderFbx7::SetEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 168 · prototype

```
void FbxReaderFbx7::SetEmbeddedFileCallback(FbxEmbeddedFileCallback * pCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814132"></a>

## FbxReaderFbx7::SupportsStreams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 169 · function

```
bool FbxReaderFbx7::SupportsStreams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-1814133"></a>

## FbxReaderFbx7::FbxReaderFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 173 · prototype

```
FbxReaderFbx7::FbxReaderFbx7(const FbxReaderFbx7 &)
```

Комментарий исходника

```
Declared, not defined.
```

<a id="sym-1814134"></a>

## FbxReaderFbx7::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxreaderfbx7.h, строка 174 · prototype

```
FbxReaderFbx7 & FbxReaderFbx7::operator =(FbxReaderFbx7 const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814135"></a>

## FbxWriterFbx5::FbxWriterFbx5

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 26 · prototype

```
FbxWriterFbx5::FbxWriterFbx5(FbxManager & pManager,FbxExporter & pExporter,int pID,FbxStatus & pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814136"></a>

## FbxWriterFbx5::~FbxWriterFbx5

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 27 · prototype

```
FbxWriterFbx5::~FbxWriterFbx5()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814137"></a>

## FbxWriterFbx5::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 29 · prototype

```
bool FbxWriterFbx5::FileCreate(char * pFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814138"></a>

## FbxWriterFbx5::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 30 · prototype

```
bool FbxWriterFbx5::FileCreate(FbxStream * pStream,void * pStreamData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814139"></a>

## FbxWriterFbx5::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 31 · prototype

```
bool FbxWriterFbx5::FileClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814140"></a>

## FbxWriterFbx5::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 32 · prototype

```
bool FbxWriterFbx5::IsFileOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814141"></a>

## FbxWriterFbx5::SetExportMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 41 · prototype

```
void FbxWriterFbx5::SetExportMode(EExportMode pMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814142"></a>

## FbxWriterFbx5::GetWriteOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 43 · prototype

```
void FbxWriterFbx5::GetWriteOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814143"></a>

## FbxWriterFbx5::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 44 · prototype

```
bool FbxWriterFbx5::Write(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814144"></a>

## FbxWriterFbx5::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 46 · prototype

```
bool FbxWriterFbx5::Write(FbxDocument * pDocument,FbxIO * pFbx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814145"></a>

## FbxWriterFbx5::PreprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 47 · prototype

```
bool FbxWriterFbx5::PreprocessScene(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814146"></a>

## FbxWriterFbx5::PostprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 48 · prototype

```
bool FbxWriterFbx5::PostprocessScene(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814147"></a>

## FbxWriterFbx5::SupportsStreams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 50 · function

```
bool FbxWriterFbx5::SupportsStreams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1814148"></a>

## FbxWriterFbx5::WriteAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 53 · prototype

```
bool FbxWriterFbx5::WriteAnimation(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814149"></a>

## FbxWriterFbx5::WriteAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 54 · prototype

```
bool FbxWriterFbx5::WriteAnimation(FbxNode & pRootNode,FbxAnimLayer * pAnimLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814150"></a>

## FbxWriterFbx5::WriteTakeNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 55 · prototype

```
void FbxWriterFbx5::WriteTakeNode(KFCurveNode * pCurveNode,bool pRescaleShininess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814151"></a>

## FbxWriterFbx5::WriteTakeNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 56 · prototype

```
bool FbxWriterFbx5::WriteTakeNode(FbxObject & pObj,FbxAnimLayer * pAnimLayer,const char * pBlockName,bool pRescaleShininess=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814152"></a>

## FbxWriterFbx5::WriteThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 58 · prototype

```
bool FbxWriterFbx5::WriteThumbnail(FbxThumbnail * pThumbnail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814153"></a>

## FbxWriterFbx5::WriteSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 59 · prototype

```
void FbxWriterFbx5::WriteSceneInfo(FbxDocumentInfo *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814154"></a>

## FbxWriterFbx5::WriteExtensionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 61 · prototype

```
bool FbxWriterFbx5::WriteExtensionSection(FbxScene & pScene,int pMediaCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814155"></a>

## FbxWriterFbx5::WriteNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 63 · prototype

```
bool FbxWriterFbx5::WriteNode(FbxNode * pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814156"></a>

## FbxWriterFbx5::WriteCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 65 · prototype

```
bool FbxWriterFbx5::WriteCameraSwitcher(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814157"></a>

## FbxWriterFbx5::WriteGobo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 67 · prototype

```
void FbxWriterFbx5::WriteGobo(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814158"></a>

## FbxWriterFbx5::WriteGoboSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 68 · prototype

```
void FbxWriterFbx5::WriteGoboSection(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814159"></a>

## FbxWriterFbx5::WriteGobo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 69 · prototype

```
void FbxWriterFbx5::WriteGobo(FbxGobo & pGobo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814160"></a>

## FbxWriterFbx5::WriteCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 71 · prototype

```
void FbxWriterFbx5::WriteCharacter(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814161"></a>

## FbxWriterFbx5::WriteCharacter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 72 · prototype

```
void FbxWriterFbx5::WriteCharacter(FbxScene & pScene,int pCharacterIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814162"></a>

## FbxWriterFbx5::WriteCharacterLinkGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 73 · prototype

```
void FbxWriterFbx5::WriteCharacterLinkGroup(FbxCharacter & pCharacter,int pCharacterGroupId,FbxScene & pScene,bool pBackwardCompatible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814163"></a>

## FbxWriterFbx5::WriteCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 74 · prototype

```
void FbxWriterFbx5::WriteCharacterLink(FbxCharacter & pCharacter,int pCharacterNodeId,FbxScene & pScene,bool pBackwardCompatible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814164"></a>

## FbxWriterFbx5::WriteFilterSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 75 · prototype

```
void FbxWriterFbx5::WriteFilterSet(FbxCharacter & pCharacter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814165"></a>

## FbxWriterFbx5::WriteControlSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 76 · prototype

```
void FbxWriterFbx5::WriteControlSet(FbxControlSet & pControlSet,FbxScene & pScene,bool pBackwardCompatible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814166"></a>

## FbxWriterFbx5::WriteControlSetLinkGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 77 · prototype

```
void FbxWriterFbx5::WriteControlSetLinkGroup(FbxControlSet & pControlSet,int pCharacterGroupId,FbxScene & pScene,bool pBackwardCompatible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814167"></a>

## FbxWriterFbx5::WriteControlSetLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 78 · prototype

```
void FbxWriterFbx5::WriteControlSetLink(FbxControlSet & pControlSet,int pCharacterNodeId,FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814168"></a>

## FbxWriterFbx5::WriteEffector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 79 · prototype

```
void FbxWriterFbx5::WriteEffector(FbxControlSet & pControlSet,int pEffectorNodeId,FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814169"></a>

## FbxWriterFbx5::WriteEffectorAux

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 80 · prototype

```
void FbxWriterFbx5::WriteEffectorAux(FbxControlSet & pControlSet,int pEffectorNodeId,FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814170"></a>

## FbxWriterFbx5::WriteCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 82 · prototype

```
int FbxWriterFbx5::WriteCharacterPose(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814171"></a>

## FbxWriterFbx5::WriteCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 83 · prototype

```
void FbxWriterFbx5::WriteCharacterPose(FbxCharacterPose & pCharacterPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814172"></a>

## FbxWriterFbx5::WritePose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 85 · prototype

```
void FbxWriterFbx5::WritePose(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814173"></a>

## FbxWriterFbx5::WritePose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 86 · prototype

```
void FbxWriterFbx5::WritePose(FbxPose & pPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814174"></a>

## FbxWriterFbx5::WriteConstraint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 88 · prototype

```
void FbxWriterFbx5::WriteConstraint(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814175"></a>

## FbxWriterFbx5::WriteGlobalLightSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 90 · prototype

```
void FbxWriterFbx5::WriteGlobalLightSettings(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814176"></a>

## FbxWriterFbx5::WriteShadowPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 91 · prototype

```
void FbxWriterFbx5::WriteShadowPlane(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814177"></a>

## FbxWriterFbx5::WriteShadowPlaneSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 92 · prototype

```
void FbxWriterFbx5::WriteShadowPlaneSection(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814178"></a>

## FbxWriterFbx5::WriteAmbientColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 93 · prototype

```
void FbxWriterFbx5::WriteAmbientColor(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814179"></a>

## FbxWriterFbx5::WriteFogOption

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 94 · prototype

```
void FbxWriterFbx5::WriteFogOption(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814180"></a>

## FbxWriterFbx5::WriteGlobalCameraAndTimeSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 96 · prototype

```
void FbxWriterFbx5::WriteGlobalCameraAndTimeSettings(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814181"></a>

## FbxWriterFbx5::WriteMedia

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 98 · prototype

```
bool FbxWriterFbx5::WriteMedia(FbxScene & pScene,bool pMediaEmbedded,int & pMediaCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814182"></a>

## FbxWriterFbx5::WriteMediaClip

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 99 · prototype

```
bool FbxWriterFbx5::WriteMediaClip(FbxString & pFileName,bool pEmbeddedMedia)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814183"></a>

## FbxWriterFbx5::WriteDefaultMedia

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 100 · prototype

```
void FbxWriterFbx5::WriteDefaultMedia()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814184"></a>

## FbxWriterFbx5::WriteNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 102 · prototype

```
bool FbxWriterFbx5::WriteNode(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814185"></a>

## FbxWriterFbx5::WriteNodeBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 103 · prototype

```
bool FbxWriterFbx5::WriteNodeBegin(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814186"></a>

## FbxWriterFbx5::WriteNodeParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 104 · prototype

```
bool FbxWriterFbx5::WriteNodeParameters(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814187"></a>

## FbxWriterFbx5::WriteNodeVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 105 · prototype

```
bool FbxWriterFbx5::WriteNodeVersion(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814188"></a>

## FbxWriterFbx5::WriteNodeShading

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 106 · prototype

```
bool FbxWriterFbx5::WriteNodeShading(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814189"></a>

## FbxWriterFbx5::WriteNodeAnimationSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 107 · prototype

```
bool FbxWriterFbx5::WriteNodeAnimationSettings(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814190"></a>

## FbxWriterFbx5::WriteNodeCullingType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 108 · prototype

```
bool FbxWriterFbx5::WriteNodeCullingType(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814191"></a>

## FbxWriterFbx5::WriteNodeLimits

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 109 · prototype

```
bool FbxWriterFbx5::WriteNodeLimits(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814192"></a>

## FbxWriterFbx5::WriteNodeProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 110 · prototype

```
bool FbxWriterFbx5::WriteNodeProperties(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814193"></a>

## FbxWriterFbx5::WriteNodeTarget

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 111 · prototype

```
bool FbxWriterFbx5::WriteNodeTarget(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814194"></a>

## FbxWriterFbx5::WriteNodeAnimatedProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 112 · prototype

```
bool FbxWriterFbx5::WriteNodeAnimatedProperties(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814195"></a>

## FbxWriterFbx5::WriteNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 113 · prototype

```
bool FbxWriterFbx5::WriteNodeAttribute(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814196"></a>

## FbxWriterFbx5::WriteNodeDefaultAttributes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 114 · prototype

```
bool FbxWriterFbx5::WriteNodeDefaultAttributes(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814197"></a>

## FbxWriterFbx5::WriteNodeChildrenList

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 115 · prototype

```
bool FbxWriterFbx5::WriteNodeChildrenList(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814198"></a>

## FbxWriterFbx5::WriteNodeEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 116 · prototype

```
bool FbxWriterFbx5::WriteNodeEnd(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814199"></a>

## FbxWriterFbx5::WriteNull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 118 · prototype

```
bool FbxWriterFbx5::WriteNull(FbxNull * pNull)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814200"></a>

## FbxWriterFbx5::WriteMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 120 · prototype

```
bool FbxWriterFbx5::WriteMarker(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814201"></a>

## FbxWriterFbx5::WriteCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 122 · prototype

```
bool FbxWriterFbx5::WriteCamera(FbxCamera & pCamera,bool pIsProducerCamera=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814202"></a>

## FbxWriterFbx5::WriteCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 124 · prototype

```
bool FbxWriterFbx5::WriteCameraSwitcher(FbxCameraSwitcher & pCameraSwitcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814203"></a>

## FbxWriterFbx5::WriteLight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 126 · prototype

```
bool FbxWriterFbx5::WriteLight(FbxLight & pLight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814204"></a>

## FbxWriterFbx5::WriteGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 128 · prototype

```
bool FbxWriterFbx5::WriteGeometry(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814205"></a>

## FbxWriterFbx5::WriteGeometryLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 129 · prototype

```
bool FbxWriterFbx5::WriteGeometryLayer(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814206"></a>

## FbxWriterFbx5::WriteGeometryTextureLayer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 130 · prototype

```
bool FbxWriterFbx5::WriteGeometryTextureLayer(FbxGeometry & pGeometry,int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814207"></a>

## FbxWriterFbx5::WriteMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 132 · prototype

```
bool FbxWriterFbx5::WriteMesh(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814208"></a>

## FbxWriterFbx5::WriteMeshVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 133 · prototype

```
bool FbxWriterFbx5::WriteMeshVertices(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814209"></a>

## FbxWriterFbx5::WriteMeshNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 134 · prototype

```
bool FbxWriterFbx5::WriteMeshNormals(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814210"></a>

## FbxWriterFbx5::WriteMeshMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 135 · prototype

```
bool FbxWriterFbx5::WriteMeshMaterial(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814211"></a>

## FbxWriterFbx5::WriteMeshTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 136 · prototype

```
bool FbxWriterFbx5::WriteMeshTexture(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814212"></a>

## FbxWriterFbx5::WriteMeshGeometryUVInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 137 · prototype

```
bool FbxWriterFbx5::WriteMeshGeometryUVInfo(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814213"></a>

## FbxWriterFbx5::WriteMeshPolyVertexIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 138 · prototype

```
bool FbxWriterFbx5::WriteMeshPolyVertexIndex(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814214"></a>

## FbxWriterFbx5::WriteMeshPolyGroupIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 139 · prototype

```
bool FbxWriterFbx5::WriteMeshPolyGroupIndex(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814215"></a>

## FbxWriterFbx5::WriteMeshVertexColors

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 140 · prototype

```
bool FbxWriterFbx5::WriteMeshVertexColors(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814216"></a>

## FbxWriterFbx5::WriteNurb

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 142 · prototype

```
bool FbxWriterFbx5::WriteNurb(FbxNurbs & pNurbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814217"></a>

## FbxWriterFbx5::WritePatch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 144 · prototype

```
bool FbxWriterFbx5::WritePatch(FbxPatch & pPatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814218"></a>

## FbxWriterFbx5::WritePatchType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 145 · prototype

```
bool FbxWriterFbx5::WritePatchType(FbxPatch & pPatch,int pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814219"></a>

## FbxWriterFbx5::WriteSkeleton

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 147 · prototype

```
bool FbxWriterFbx5::WriteSkeleton(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814220"></a>

## FbxWriterFbx5::WriteSkeletonRoot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 148 · prototype

```
bool FbxWriterFbx5::WriteSkeletonRoot(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814221"></a>

## FbxWriterFbx5::WriteSkeletonLimb

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 149 · prototype

```
bool FbxWriterFbx5::WriteSkeletonLimb(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814222"></a>

## FbxWriterFbx5::WriteSkeletonLimbNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 150 · prototype

```
bool FbxWriterFbx5::WriteSkeletonLimbNode(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814223"></a>

## FbxWriterFbx5::WriteSkeletonEffector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 151 · prototype

```
bool FbxWriterFbx5::WriteSkeletonEffector(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814224"></a>

## FbxWriterFbx5::WriteOpticalReference

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 153 · prototype

```
bool FbxWriterFbx5::WriteOpticalReference(FbxOpticalReference & pOpticalReference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814225"></a>

## FbxWriterFbx5::WriteTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 155 · prototype

```
bool FbxWriterFbx5::WriteTexture(FbxFileTexture & pTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814226"></a>

## FbxWriterFbx5::WriteSurfaceMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 156 · prototype

```
bool FbxWriterFbx5::WriteSurfaceMaterial(FbxSurfaceMaterial & pMaterial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814227"></a>

## FbxWriterFbx5::WriteLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 157 · prototype

```
bool FbxWriterFbx5::WriteLink(FbxCluster & pCluster)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814228"></a>

## FbxWriterFbx5::WriteShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 158 · prototype

```
bool FbxWriterFbx5::WriteShape(FbxShape & pShape,FbxString pShapeName,FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814229"></a>

## FbxWriterFbx5::WriteProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 160 · prototype

```
bool FbxWriterFbx5::WriteProperties(FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814230"></a>

## FbxWriterFbx5::FindString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 162 · prototype

```
int FbxWriterFbx5::FindString(FbxString pString,FbxArray<FbxString * > & pStringArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814231"></a>

## FbxWriterFbx5::FindShapeValidIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 163 · prototype

```
void FbxWriterFbx5::FindShapeValidIndices(FbxArray<FbxVector4> & pGeometryControlPoints,FbxArray<FbxVector4> & pShapeControlPoints,FbxArray<int> & lValidIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814232"></a>

## FbxWriterFbx5::ConvertShapeNamesToV5Format

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 165 · prototype

```
void FbxWriterFbx5::ConvertShapeNamesToV5Format(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814233"></a>

## FbxWriterFbx5::RevertShapeNamesToV6Format

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 166 · prototype

```
void FbxWriterFbx5::RevertShapeNamesToV6Format(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814234"></a>

## FbxWriterFbx5::WritePassword

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 168 · prototype

```
void FbxWriterFbx5::WritePassword()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814235"></a>

## FbxWriterFbx5::FindAnimatedChannels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 170 · prototype

```
void FbxWriterFbx5::FindAnimatedChannels(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814236"></a>

## FbxWriterFbx5::ClearAnimatedChannels

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 171 · prototype

```
void FbxWriterFbx5::ClearAnimatedChannels()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814237"></a>

## FbxWriterFbx5::WriteSceneGenericPersistenceSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 173 · prototype

```
void FbxWriterFbx5::WriteSceneGenericPersistenceSection(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814238"></a>

## FbxWriterFbx5::ForceKFCurveNodesOnTRS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 175 · prototype

```
void FbxWriterFbx5::ForceKFCurveNodesOnTRS(FbxNode * pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814239"></a>

## FbxWriterFbx5::SetPivotStateRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 176 · prototype

```
void FbxWriterFbx5::SetPivotStateRecursive(FbxNode * pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814240"></a>

## FbxWriterFbx5::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx5.h, строка 179 · function

```
FbxWriterFbx5 & FbxWriterFbx5::operator =(const FbxWriterFbx5 &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 179–179

```
179 Возвращает *this
```

<a id="sym-1814241"></a>

## FbxWriterFbx6::FbxWriterFbx6

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 29 · prototype

```
FbxWriterFbx6::FbxWriterFbx6(FbxManager & pManager,FbxExporter & pExporter,int pID,FbxStatus & pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814242"></a>

## FbxWriterFbx6::~FbxWriterFbx6

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 30 · prototype

```
FbxWriterFbx6::~FbxWriterFbx6()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814243"></a>

## FbxWriterFbx6::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 32 · prototype

```
bool FbxWriterFbx6::FileCreate(char * pFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814244"></a>

## FbxWriterFbx6::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 33 · prototype

```
bool FbxWriterFbx6::FileCreate(FbxStream * pStream,void * pStreamData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814245"></a>

## FbxWriterFbx6::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 34 · prototype

```
bool FbxWriterFbx6::FileClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814246"></a>

## FbxWriterFbx6::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 35 · prototype

```
bool FbxWriterFbx6::IsFileOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814247"></a>

## FbxWriterFbx6::SetExportMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 39 · prototype

```
void FbxWriterFbx6::SetExportMode(EExportMode pMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814248"></a>

## FbxWriterFbx6::GetWriteOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 41 · prototype

```
void FbxWriterFbx6::GetWriteOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814249"></a>

## FbxWriterFbx6::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 42 · prototype

```
bool FbxWriterFbx6::Write(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814250"></a>

## FbxWriterFbx6::PreprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 43 · prototype

```
bool FbxWriterFbx6::PreprocessScene(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814251"></a>

## FbxWriterFbx6::PostprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 44 · prototype

```
bool FbxWriterFbx6::PostprocessScene(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814252"></a>

## FbxWriterFbx6::PluginWriteParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 46 · prototype

```
void FbxWriterFbx6::PluginWriteParameters(FbxObject & pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814253"></a>

## FbxWriterFbx6::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 48 · prototype

```
bool FbxWriterFbx6::Write(FbxDocument * pDocument,FbxIO * pFbx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814254"></a>

## FbxWriterFbx6::SetProgressHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 49 · prototype

```
void FbxWriterFbx6::SetProgressHandler(FbxProgress * pProgress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814255"></a>

## FbxWriterFbx6::SetEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 50 · prototype

```
void FbxWriterFbx6::SetEmbeddedFileCallback(FbxEmbeddedFileCallback * pCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814256"></a>

## FbxWriterFbx6::SupportsStreams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 52 · function

```
bool FbxWriterFbx6::SupportsStreams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1814257"></a>

## FbxWriterFbx6::ConvertShapePropertyToOldStyle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 56 · prototype

```
void FbxWriterFbx6::ConvertShapePropertyToOldStyle(FbxScene & pScene)
```

Комментарий исходника

```
************************* new writer **************************
```

<a id="sym-1814258"></a>

## FbxWriterFbx6::ConvertShapePropertyToNewStyle

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 57 · prototype

```
void FbxWriterFbx6::ConvertShapePropertyToNewStyle(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814259"></a>

## FbxWriterFbx6::BuildObjectDefinition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 58 · prototype

```
void FbxWriterFbx6::BuildObjectDefinition(FbxDocument * pDocument,Fbx6TypeDefinition & pDefinitions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814260"></a>

## FbxWriterFbx6::SetObjectWriteSupport

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 59 · prototype

```
void FbxWriterFbx6::SetObjectWriteSupport(const Fbx6TypeDefinition & pDefinitions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814261"></a>

## FbxWriterFbx6::WriteDescriptionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 60 · prototype

```
bool FbxWriterFbx6::WriteDescriptionSection(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814262"></a>

## FbxWriterFbx6::WriteReferenceSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 61 · prototype

```
bool FbxWriterFbx6::WriteReferenceSection(FbxDocument * pDocument,Fbx6TypeWriteReferences & pReferences)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814263"></a>

## FbxWriterFbx6::WriteObjectDefinition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 62 · prototype

```
void FbxWriterFbx6::WriteObjectDefinition(FbxDocument * pDocument,Fbx6TypeDefinition & pDefinitions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814264"></a>

## FbxWriterFbx6::WriteObjectProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 63 · prototype

```
void FbxWriterFbx6::WriteObjectProperties(FbxDocument * pDocument,Fbx6TypeDefinition & pDefinitions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814265"></a>

## FbxWriterFbx6::FlattenDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 65 · prototype

```
void FbxWriterFbx6::FlattenDocument(FbxDocument * pDocument,Fbx6TypeObjectHierarchy & pDocHierarchy,bool pFirstCall=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814266"></a>

## FbxWriterFbx6::UnFlattenDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 66 · prototype

```
void FbxWriterFbx6::UnFlattenDocument(FbxDocument * pDocument,Fbx6TypeObjectHierarchy & pDocHierarchy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814267"></a>

## FbxWriterFbx6::WriteObjectHeaderAndReferenceIfAny

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 67 · prototype

```
bool FbxWriterFbx6::WriteObjectHeaderAndReferenceIfAny(FbxObject & pObj,const char * pObjectType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1814268"></a>

## FbxWriterFbx6::GetObjectIndirection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 69 · prototype

```
FbxObject * FbxWriterFbx6::GetObjectIndirection(FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814269"></a>

## FbxWriterFbx6::WriteObjectConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 70 · prototype

```
void FbxWriterFbx6::WriteObjectConnections(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814270"></a>

## FbxWriterFbx6::WriteTakesAndAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 71 · prototype

```
void FbxWriterFbx6::WriteTakesAndAnimation(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814271"></a>

## FbxWriterFbx6::WriteConstraints

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 73 · prototype

```
void FbxWriterFbx6::WriteConstraints(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814272"></a>

## FbxWriterFbx6::WriteConstraint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 74 · prototype

```
void FbxWriterFbx6::WriteConstraint(FbxConstraint & pConstraint,FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814273"></a>

## FbxWriterFbx6::WriteGeometryWeightedMap

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 76 · prototype

```
void FbxWriterFbx6::WriteGeometryWeightedMap(FbxGeometryWeightedMap & pGeometryWeightedMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814274"></a>

## FbxWriterFbx6::WriteNodeAttributes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 77 · prototype

```
void FbxWriterFbx6::WriteNodeAttributes(const FbxDocument & pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814275"></a>

## FbxWriterFbx6::WriteAllGeometries

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 78 · prototype

```
void FbxWriterFbx6::WriteAllGeometries(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814276"></a>

## FbxWriterFbx6::WriteAllGeometryWeightedMaps

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 80 · prototype

```
void FbxWriterFbx6::WriteAllGeometryWeightedMaps(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814277"></a>

## FbxWriterFbx6::WriteCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 82 · prototype

```
int FbxWriterFbx6::WriteCharacterPose(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814278"></a>

## FbxWriterFbx6::WriteCharacterPose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 83 · prototype

```
void FbxWriterFbx6::WriteCharacterPose(FbxCharacterPose & pCharacterPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814279"></a>

## FbxWriterFbx6::WriteCharacterLinkGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 85 · prototype

```
void FbxWriterFbx6::WriteCharacterLinkGroup(FbxCharacter & pCharacter,int pCharacterGroupId,FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814280"></a>

## FbxWriterFbx6::WriteCharacterLink

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 86 · prototype

```
void FbxWriterFbx6::WriteCharacterLink(FbxCharacter & pCharacter,int pCharacterNodeId,FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814281"></a>

## FbxWriterFbx6::WriteCharacterLinkRotationSpace

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 87 · prototype

```
void FbxWriterFbx6::WriteCharacterLinkRotationSpace(FbxCharacterLink & pCharacterLink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814282"></a>

## FbxWriterFbx6::WriteControlSetPlug

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 89 · prototype

```
void FbxWriterFbx6::WriteControlSetPlug(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814283"></a>

## FbxWriterFbx6::WriteNodes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 92 · prototype

```
bool FbxWriterFbx6::WriteNodes(FbxScene & pScene,bool pIncludeRoot)
```

Комментарий исходника

```
************************* new writer **************************
```

<a id="sym-1814284"></a>

## FbxWriterFbx6::WriteNodes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 93 · prototype

```
bool FbxWriterFbx6::WriteNodes(const FbxDocument & pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814285"></a>

## FbxWriterFbx6::WriteObjectProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 96 · prototype

```
bool FbxWriterFbx6::WriteObjectProperties(FbxObject * pObject)
```

Комментарий исходника

```
************************* kept functions **************************
```

<a id="sym-1814286"></a>

## FbxWriterFbx6::WriteObjectPropertiesAndFlags

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 97 · prototype

```
bool FbxWriterFbx6::WriteObjectPropertiesAndFlags(FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814287"></a>

## FbxWriterFbx6::WriteContainers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 99 · prototype

```
bool FbxWriterFbx6::WriteContainers(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814288"></a>

## FbxWriterFbx6::WriteNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 101 · prototype

```
bool FbxWriterFbx6::WriteNode(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814289"></a>

## FbxWriterFbx6::WriteNodeBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 102 · prototype

```
bool FbxWriterFbx6::WriteNodeBegin(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814290"></a>

## FbxWriterFbx6::WriteNodeEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 103 · prototype

```
bool FbxWriterFbx6::WriteNodeEnd(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814291"></a>

## FbxWriterFbx6::WriteNodeParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 104 · prototype

```
bool FbxWriterFbx6::WriteNodeParameters(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814292"></a>

## FbxWriterFbx6::WriteNodeVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 105 · prototype

```
bool FbxWriterFbx6::WriteNodeVersion(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814293"></a>

## FbxWriterFbx6::WriteNodeAnimationSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 106 · prototype

```
bool FbxWriterFbx6::WriteNodeAnimationSettings(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814294"></a>

## FbxWriterFbx6::WriteNodeShading

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 107 · prototype

```
bool FbxWriterFbx6::WriteNodeShading(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814295"></a>

## FbxWriterFbx6::WriteNodeCullingType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 108 · prototype

```
bool FbxWriterFbx6::WriteNodeCullingType(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814296"></a>

## FbxWriterFbx6::WriteNodeAttribute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 109 · prototype

```
bool FbxWriterFbx6::WriteNodeAttribute(FbxNodeAttribute * pNodeAttribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814297"></a>

## FbxWriterFbx6::WriteNodeProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 110 · prototype

```
bool FbxWriterFbx6::WriteNodeProperties(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814298"></a>

## FbxWriterFbx6::WriteNodeType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 112 · prototype

```
bool FbxWriterFbx6::WriteNodeType(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814299"></a>

## FbxWriterFbx6::WriteNull

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 113 · prototype

```
bool FbxWriterFbx6::WriteNull(FbxNull * pNull)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814300"></a>

## FbxWriterFbx6::WriteMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 114 · prototype

```
bool FbxWriterFbx6::WriteMarker(FbxNode & pNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814301"></a>

## FbxWriterFbx6::WriteSkeleton

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 115 · prototype

```
bool FbxWriterFbx6::WriteSkeleton(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814302"></a>

## FbxWriterFbx6::WriteSkeletonRoot

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 116 · prototype

```
bool FbxWriterFbx6::WriteSkeletonRoot(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814303"></a>

## FbxWriterFbx6::WriteSkeletonLimb

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 117 · prototype

```
bool FbxWriterFbx6::WriteSkeletonLimb(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814304"></a>

## FbxWriterFbx6::WriteSkeletonLimbNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 118 · prototype

```
bool FbxWriterFbx6::WriteSkeletonLimbNode(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814305"></a>

## FbxWriterFbx6::WriteSkeletonEffector

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 119 · prototype

```
bool FbxWriterFbx6::WriteSkeletonEffector(FbxSkeleton & pSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814306"></a>

## FbxWriterFbx6::WriteGenericNodes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 120 · prototype

```
bool FbxWriterFbx6::WriteGenericNodes(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814307"></a>

## FbxWriterFbx6::WriteGeometry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 122 · prototype

```
bool FbxWriterFbx6::WriteGeometry(FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814308"></a>

## FbxWriterFbx6::WriteMesh

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 123 · prototype

```
bool FbxWriterFbx6::WriteMesh(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814309"></a>

## FbxWriterFbx6::WriteMeshSmoothness

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 124 · prototype

```
bool FbxWriterFbx6::WriteMeshSmoothness(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814310"></a>

## FbxWriterFbx6::WriteMeshVertices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 125 · prototype

```
bool FbxWriterFbx6::WriteMeshVertices(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814311"></a>

## FbxWriterFbx6::WriteMeshPolyVertexIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 126 · prototype

```
bool FbxWriterFbx6::WriteMeshPolyVertexIndex(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814312"></a>

## FbxWriterFbx6::WriteMeshEdges

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 127 · prototype

```
bool FbxWriterFbx6::WriteMeshEdges(FbxMesh & pMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814313"></a>

## FbxWriterFbx6::WriteNurb

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 128 · prototype

```
bool FbxWriterFbx6::WriteNurb(FbxNurbs & pNurbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814314"></a>

## FbxWriterFbx6::WriteNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 129 · prototype

```
bool FbxWriterFbx6::WriteNurbsSurface(FbxNurbsSurface & pNurbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814315"></a>

## FbxWriterFbx6::WriteNurbsCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 130 · prototype

```
bool FbxWriterFbx6::WriteNurbsCurve(FbxNurbsCurve & pNurbsCurve)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814316"></a>

## FbxWriterFbx6::WriteTrimNurbsSurface

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 131 · prototype

```
bool FbxWriterFbx6::WriteTrimNurbsSurface(FbxTrimNurbsSurface & pNurbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814317"></a>

## FbxWriterFbx6::WriteBoundary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 132 · prototype

```
bool FbxWriterFbx6::WriteBoundary(FbxBoundary & pBoundary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814318"></a>

## FbxWriterFbx6::WriteSubdiv

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 133 · prototype

```
bool FbxWriterFbx6::WriteSubdiv(FbxSubDiv & pSubdiv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814319"></a>

## FbxWriterFbx6::WritePatch

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 135 · prototype

```
bool FbxWriterFbx6::WritePatch(FbxPatch & pPatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814320"></a>

## FbxWriterFbx6::WritePatchType

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 136 · prototype

```
bool FbxWriterFbx6::WritePatchType(FbxPatch & pPatch,int pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814321"></a>

## FbxWriterFbx6::WriteDeformers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 138 · prototype

```
bool FbxWriterFbx6::WriteDeformers(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814322"></a>

## FbxWriterFbx6::WriteSkin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 139 · prototype

```
bool FbxWriterFbx6::WriteSkin(FbxSkin & pSkin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814323"></a>

## FbxWriterFbx6::WriteVertexCacheDeformer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 140 · prototype

```
bool FbxWriterFbx6::WriteVertexCacheDeformer(FbxVertexCacheDeformer & pDeformer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814324"></a>

## FbxWriterFbx6::WriteCluster

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 141 · prototype

```
bool FbxWriterFbx6::WriteCluster(FbxCluster & pCluster)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814325"></a>

## FbxWriterFbx6::WriteShape

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 142 · prototype

```
bool FbxWriterFbx6::WriteShape(FbxShape & pShape,FbxString pShapeName,FbxGeometry & pGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814326"></a>

## FbxWriterFbx6::FindShapeValidIndices

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 143 · prototype

```
void FbxWriterFbx6::FindShapeValidIndices(FbxArray<FbxVector4> & pGeometryControlPoints,FbxArray<FbxVector4> & pShapeControlPoints,FbxArray<int> & lValidIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814327"></a>

## FbxWriterFbx6::WriteFbxLayerElementNormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 145 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementNormals(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814328"></a>

## FbxWriterFbx6::WriteFbxLayerElementBinormals

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 146 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementBinormals(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814329"></a>

## FbxWriterFbx6::WriteFbxLayerElementTangents

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 147 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementTangents(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814330"></a>

## FbxWriterFbx6::WriteFbxLayerElementMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 148 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementMaterials(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814331"></a>

## FbxWriterFbx6::WriteFbxLayerElementTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 149 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementTextures(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814332"></a>

## FbxWriterFbx6::WriteFbxLayerElementTexturesChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 150 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementTexturesChannel(FbxLayerContainer & pLayerContainer,FbxLayerElement::EType pTextureType,FbxMultiMap & pLayerIndexSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814333"></a>

## FbxWriterFbx6::WriteFbxLayerElementUVsChannel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 151 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementUVsChannel(FbxLayerContainer & pLayerContainer,FbxLayerElement::EType pTextureType,FbxMultiMap & pLayerIndexSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814334"></a>

## FbxWriterFbx6::WriteFbxLayerElementPolygonGroups

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 153 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementPolygonGroups(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814335"></a>

## FbxWriterFbx6::WriteFbxLayerElementVertexColors

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 154 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementVertexColors(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814336"></a>

## FbxWriterFbx6::WriteFbxLayerElementUVs

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 155 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementUVs(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814337"></a>

## FbxWriterFbx6::WriteFbxLayerElementSmoothing

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 156 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementSmoothing(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814338"></a>

## FbxWriterFbx6::WriteFbxLayerElementUserData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 157 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementUserData(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814339"></a>

## FbxWriterFbx6::WriteFbxLayerElementVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 158 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementVisibility(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814340"></a>

## FbxWriterFbx6::WriteFbxLayerElementVertexCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 159 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementVertexCrease(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814341"></a>

## FbxWriterFbx6::WriteFbxLayerElementEdgeCrease

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 160 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementEdgeCrease(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814342"></a>

## FbxWriterFbx6::WriteFbxLayerElementHole

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 161 · prototype

```
bool FbxWriterFbx6::WriteFbxLayerElementHole(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814343"></a>

## FbxWriterFbx6::WriteLayers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 163 · prototype

```
bool FbxWriterFbx6::WriteLayers(FbxLayerContainer & pLayerContainer,FbxMultiMap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814344"></a>

## FbxWriterFbx6::MapLayeredTextureIndexToConnectionIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 164 · prototype

```
int FbxWriterFbx6::MapLayeredTextureIndexToConnectionIndex(FbxNode * pNode,void * pLET,int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814345"></a>

## FbxWriterFbx6::WriteMaterials

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 166 · prototype

```
bool FbxWriterFbx6::WriteMaterials(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814346"></a>

## FbxWriterFbx6::WriteSurfaceMaterial

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 167 · prototype

```
bool FbxWriterFbx6::WriteSurfaceMaterial(FbxSurfaceMaterial & pMaterial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814347"></a>

## FbxWriterFbx6::WritePose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 169 · prototype

```
bool FbxWriterFbx6::WritePose(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814348"></a>

## FbxWriterFbx6::WriteFieldConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 172 · prototype

```
bool FbxWriterFbx6::WriteFieldConnection(FbxDocument * pDocument,FbxObject * pSrcObject,FbxDocument * pDstDocument)
```

Комментарий исходника

```
Write Connections
```

<a id="sym-1814349"></a>

## FbxWriterFbx6::WriteFieldConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 173 · prototype

```
bool FbxWriterFbx6::WriteFieldConnection(FbxDocument * pDocument,FbxObject * pSrc,FbxObject * pDst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814350"></a>

## FbxWriterFbx6::WriteFieldConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 174 · prototype

```
bool FbxWriterFbx6::WriteFieldConnection(FbxDocument * pDocument,FbxObject * pSrc,FbxProperty & pDst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814351"></a>

## FbxWriterFbx6::WriteFieldConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 175 · prototype

```
bool FbxWriterFbx6::WriteFieldConnection(FbxDocument * pDocument,FbxProperty & pSrc,FbxObject * pDst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814352"></a>

## FbxWriterFbx6::WriteFieldConnection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 176 · prototype

```
bool FbxWriterFbx6::WriteFieldConnection(FbxDocument * pDocument,FbxProperty & pSrc,FbxProperty & pDst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814353"></a>

## FbxWriterFbx6::WriteObjectConnections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 178 · prototype

```
void FbxWriterFbx6::WriteObjectConnections(FbxDocument * pDocument,FbxObject * pObject,bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814354"></a>

## FbxWriterFbx6::WriteCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 180 · prototype

```
bool FbxWriterFbx6::WriteCamera(FbxCamera & pCamera)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814355"></a>

## FbxWriterFbx6::WriteCameraStereo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 181 · prototype

```
bool FbxWriterFbx6::WriteCameraStereo(FbxCameraStereo & pCameraStereo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814356"></a>

## FbxWriterFbx6::WriteLight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 182 · prototype

```
bool FbxWriterFbx6::WriteLight(FbxLight & pLight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814357"></a>

## FbxWriterFbx6::WriteCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 183 · prototype

```
bool FbxWriterFbx6::WriteCameraSwitcher(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814358"></a>

## FbxWriterFbx6::WriteCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 184 · prototype

```
bool FbxWriterFbx6::WriteCameraSwitcher(FbxCameraSwitcher & pCameraSwitcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814359"></a>

## FbxWriterFbx6::WriteTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 186 · prototype

```
bool FbxWriterFbx6::WriteTextures(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814360"></a>

## FbxWriterFbx6::WriteTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 187 · prototype

```
bool FbxWriterFbx6::WriteTexture(FbxFileTexture & pTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814361"></a>

## FbxWriterFbx6::WriteTimeWarps

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 189 · prototype

```
bool FbxWriterFbx6::WriteTimeWarps(FbxDocument * pDocument,FbxAnimStack * pAnimStack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814362"></a>

## FbxWriterFbx6::WriteThumbnails

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 190 · prototype

```
bool FbxWriterFbx6::WriteThumbnails(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814363"></a>

## FbxWriterFbx6::WriteThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 191 · prototype

```
bool FbxWriterFbx6::WriteThumbnail(FbxThumbnail & pThumbnail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814364"></a>

## FbxWriterFbx6::WriteCaches

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 193 · prototype

```
bool FbxWriterFbx6::WriteCaches(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814365"></a>

## FbxWriterFbx6::WriteCache

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 194 · prototype

```
bool FbxWriterFbx6::WriteCache(FbxCache & pCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814366"></a>

## FbxWriterFbx6::WriteBindingTables

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 196 · prototype

```
bool FbxWriterFbx6::WriteBindingTables(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814367"></a>

## FbxWriterFbx6::WriteBindingTable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 197 · prototype

```
bool FbxWriterFbx6::WriteBindingTable(FbxBindingTable & pTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814368"></a>

## FbxWriterFbx6::WriteBindingOperators

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 199 · prototype

```
bool FbxWriterFbx6::WriteBindingOperators(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814369"></a>

## FbxWriterFbx6::WriteBindingOperator

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 200 · prototype

```
bool FbxWriterFbx6::WriteBindingOperator(FbxBindingOperator & pOperator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814370"></a>

## FbxWriterFbx6::WriteImplementations

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 202 · prototype

```
bool FbxWriterFbx6::WriteImplementations(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814371"></a>

## FbxWriterFbx6::WriteImplementation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 203 · prototype

```
bool FbxWriterFbx6::WriteImplementation(FbxImplementation & pImplementation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814372"></a>

## FbxWriterFbx6::WriteCollections

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 205 · prototype

```
bool FbxWriterFbx6::WriteCollections(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814373"></a>

## FbxWriterFbx6::WriteCollection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 206 · prototype

```
bool FbxWriterFbx6::WriteCollection(FbxCollection & pImplementation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814374"></a>

## FbxWriterFbx6::WriteDocuments

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 208 · prototype

```
bool FbxWriterFbx6::WriteDocuments(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814375"></a>

## FbxWriterFbx6::WriteDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 209 · prototype

```
bool FbxWriterFbx6::WriteDocument(FbxDocument & pSubDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814376"></a>

## FbxWriterFbx6::WriteLayeredTextures

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 211 · prototype

```
bool FbxWriterFbx6::WriteLayeredTextures(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814377"></a>

## FbxWriterFbx6::WriteLayeredTexture

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 212 · prototype

```
bool FbxWriterFbx6::WriteLayeredTexture(FbxLayeredTexture & pTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814378"></a>

## FbxWriterFbx6::WriteGobo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 214 · prototype

```
void FbxWriterFbx6::WriteGobo(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814379"></a>

## FbxWriterFbx6::WriteGoboSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 215 · prototype

```
void FbxWriterFbx6::WriteGoboSection(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814380"></a>

## FbxWriterFbx6::WriteGobo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 216 · prototype

```
void FbxWriterFbx6::WriteGobo(FbxGobo & pGobo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814381"></a>

## FbxWriterFbx6::WriteVideos

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 218 · prototype

```
bool FbxWriterFbx6::WriteVideos(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814382"></a>

## FbxWriterFbx6::WriteVideo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 219 · prototype

```
bool FbxWriterFbx6::WriteVideo(FbxVideo & pVideo,FbxString & pFileName,bool pEmbeddedMedia)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814383"></a>

## FbxWriterFbx6::WriteAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 221 · prototype

```
bool FbxWriterFbx6::WriteAnimation(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814384"></a>

## FbxWriterFbx6::WriteAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 222 · prototype

```
bool FbxWriterFbx6::WriteAnimation(FbxDocument * pDocument,FbxAnimLayer * pAnimLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814385"></a>

## FbxWriterFbx6::WriteFCurves

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 224 · prototype

```
bool FbxWriterFbx6::WriteFCurves(FbxObject & pObject,FbxAnimLayer * pAnimLayer,const char * pBlockName,bool pKeepBlockOpen=false,bool pRescaleShininess=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814386"></a>

## FbxWriterFbx6::WritePose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 226 · prototype

```
void FbxWriterFbx6::WritePose(FbxPose & pPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814387"></a>

## FbxWriterFbx6::WriteSelectionNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 228 · prototype

```
bool FbxWriterFbx6::WriteSelectionNode(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814388"></a>

## FbxWriterFbx6::WriteSelectionNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 229 · prototype

```
void FbxWriterFbx6::WriteSelectionNode(FbxSelectionNode & pSelectionNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814389"></a>

## FbxWriterFbx6::WriteSelectionSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 231 · prototype

```
bool FbxWriterFbx6::WriteSelectionSet(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814390"></a>

## FbxWriterFbx6::WriteSelectionSet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 232 · prototype

```
void FbxWriterFbx6::WriteSelectionSet(FbxSelectionSet & pSelectionSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814391"></a>

## FbxWriterFbx6::WriteThumbnail

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 234 · prototype

```
bool FbxWriterFbx6::WriteThumbnail(FbxThumbnail * pThumbnail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814392"></a>

## FbxWriterFbx6::WriteSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 236 · prototype

```
void FbxWriterFbx6::WriteSceneInfo(FbxDocumentInfo *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814393"></a>

## FbxWriterFbx6::WriteGlobalSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 237 · prototype

```
void FbxWriterFbx6::WriteGlobalSettings(FbxGlobalSettings & pGlobalSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814394"></a>

## FbxWriterFbx6::WriteExtensionSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 239 · prototype

```
bool FbxWriterFbx6::WriteExtensionSection(FbxScene & pScene,int pMediaCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814395"></a>

## FbxWriterFbx6::FindString

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 241 · prototype

```
int FbxWriterFbx6::FindString(FbxString pString,FbxArray<FbxString * > & pStringArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814396"></a>

## FbxWriterFbx6::WriteGlobalLightSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 244 · prototype

```
void FbxWriterFbx6::WriteGlobalLightSettings(FbxScene & pScene)
```

Комментарий исходника

```
**************** Function that write in the v5 section*****************
```

<a id="sym-1814397"></a>

## FbxWriterFbx6::WriteShadowPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 245 · prototype

```
void FbxWriterFbx6::WriteShadowPlane(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814398"></a>

## FbxWriterFbx6::WriteShadowPlaneSection

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 246 · prototype

```
void FbxWriterFbx6::WriteShadowPlaneSection(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814399"></a>

## FbxWriterFbx6::WriteAmbientColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 247 · prototype

```
void FbxWriterFbx6::WriteAmbientColor(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814400"></a>

## FbxWriterFbx6::WriteFogOption

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 248 · prototype

```
void FbxWriterFbx6::WriteFogOption(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814401"></a>

## FbxWriterFbx6::WriteGlobalCameraSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 250 · prototype

```
void FbxWriterFbx6::WriteGlobalCameraSettings(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814402"></a>

## FbxWriterFbx6::WriteGlobalTimeSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 251 · prototype

```
void FbxWriterFbx6::WriteGlobalTimeSettings(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814403"></a>

## FbxWriterFbx6::WritePassword

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 254 · prototype

```
void FbxWriterFbx6::WritePassword()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814404"></a>

## FbxWriterFbx6::WriteLayeredAnimation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 256 · prototype

```
void FbxWriterFbx6::WriteLayeredAnimation(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814405"></a>

## FbxWriterFbx6::WritePropertyTemplate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 259 · prototype

```
void FbxWriterFbx6::WritePropertyTemplate(FbxClassId pClassId,FbxDocument * pDocument,bool & pVisitedNodeClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814406"></a>

## FbxWriterFbx6::WriteProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 260 · prototype

```
void FbxWriterFbx6::WriteProperty(FbxProperty & pProperty,bool lSetNodeAttributeFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814407"></a>

## FbxWriterFbx6::ConnectTimeWarp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 261 · prototype

```
void FbxWriterFbx6::ConnectTimeWarp(FbxAnimCurveNode * pCurveNode,KFCurveNode * pFCurveNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814408"></a>

## FbxWriterFbx6::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 263 · prototype

```
FbxWriterFbx6 & FbxWriterFbx6::operator =(const FbxWriterFbx6 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814409"></a>

## FbxWriterFbx6::ReplaceUnsupportedProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 302 · prototype

```
void FbxWriterFbx6::ReplaceUnsupportedProperties(FbxScene * pScene,bool pPreprocessPass,int pFormatV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814410"></a>

## FbxWriterFbx6::StoreUnsupportedProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 303 · prototype

```
void FbxWriterFbx6::StoreUnsupportedProperty(FbxObject * pObject,FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814411"></a>

## FbxWriterFbx6::IsLeafRoll

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 304 · prototype

```
bool FbxWriterFbx6::IsLeafRoll(const FbxString & pNameWithoutNameSpacePrefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814412"></a>

## IsNameUnique

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx6.h, строка 310 · prototype

```
bool IsNameUnique(FbxScene & pScene,FbxObject * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814413"></a>

## FbxWriterFbx7::FbxWriterFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 32 · prototype

```
FbxWriterFbx7::FbxWriterFbx7(FbxManager & pManager,FbxExporter & pExporter,int pID,FbxStatus & pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814414"></a>

## FbxWriterFbx7::FbxWriterFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 33 · prototype

```
FbxWriterFbx7::FbxWriterFbx7(FbxManager & pManager,FbxExporter & pExporter,EExportMode pMode,int pID,FbxStatus & pStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814415"></a>

## FbxWriterFbx7::~FbxWriterFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 34 · prototype

```
FbxWriterFbx7::~FbxWriterFbx7()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814416"></a>

## FbxWriterFbx7::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 36 · prototype

```
bool FbxWriterFbx7::FileCreate(char * pFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814417"></a>

## FbxWriterFbx7::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 37 · prototype

```
bool FbxWriterFbx7::FileCreate(FbxStream * pStream,void * pStreamData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814418"></a>

## FbxWriterFbx7::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 38 · prototype

```
bool FbxWriterFbx7::FileClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814419"></a>

## FbxWriterFbx7::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 39 · prototype

```
bool FbxWriterFbx7::IsFileOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814420"></a>

## FbxWriterFbx7::GetWriteOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 41 · prototype

```
void FbxWriterFbx7::GetWriteOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814421"></a>

## FbxWriterFbx7::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 42 · prototype

```
bool FbxWriterFbx7::Write(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814422"></a>

## FbxWriterFbx7::PreprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 43 · prototype

```
bool FbxWriterFbx7::PreprocessScene(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814423"></a>

## FbxWriterFbx7::PostprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 44 · prototype

```
bool FbxWriterFbx7::PostprocessScene(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814424"></a>

## FbxWriterFbx7::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 45 · prototype

```
bool FbxWriterFbx7::Write(FbxDocument * pDocument,FbxIO * pFbx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814425"></a>

## FbxWriterFbx7::PluginWriteParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 47 · prototype

```
void FbxWriterFbx7::PluginWriteParameters(FbxObject & pParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814426"></a>

## FbxWriterFbx7::SetProgressHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 49 · prototype

```
void FbxWriterFbx7::SetProgressHandler(FbxProgress * pProgress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814427"></a>

## FbxWriterFbx7::SetEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 50 · prototype

```
void FbxWriterFbx7::SetEmbeddedFileCallback(FbxEmbeddedFileCallback * pCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814428"></a>

## FbxWriterFbx7::SetExportMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 51 · prototype

```
void FbxWriterFbx7::SetExportMode(EExportMode pMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814429"></a>

## FbxWriterFbx7::SupportsStreams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 53 · function

```
bool FbxWriterFbx7::SupportsStreams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1814430"></a>

## FbxWriterFbx7::FbxWriterFbx7

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 57 · prototype

```
FbxWriterFbx7::FbxWriterFbx7(const FbxWriterFbx7 &)
```

Комментарий исходника

```
Declared, not defined.
```

<a id="sym-1814431"></a>

## FbxWriterFbx7::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 58 · prototype

```
FbxWriterFbx7 & FbxWriterFbx7::operator =(const FbxWriterFbx7 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814432"></a>

## FbxWriterFbx7::StoreUnsupportedProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 62 · prototype

```
void FbxWriterFbx7::StoreUnsupportedProperty(FbxObject * pObject,FbxProperty & pProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814433"></a>

## FbxWriterFbx7::MakeNonSavableAndRemember

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbx/fbxwriterfbx7.h, строка 64 · prototype

```
void FbxWriterFbx7::MakeNonSavableAndRemember(FbxObject * pObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814434"></a>

## FbxBase64Decoder::Decode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxbase64coder.h, строка 32 · prototype

```
int FbxBase64Decoder::Decode(const void * pInBuffer,int pInSize,void * pOutBuffer,int pOutSize)
```

Комментарий исходника

```
Decodes the input buffer.
\param pInBuffer the input buffer containing Base64 data.
\param pInSize the size of the input data in bytes (must be a multiple of 4)
\param pOutBuffer the destination buffer.
\param pOutSize the capacity of the output buffer in bytes.
\return the number of bytes put in the output buffer, or -1 if the output buffer is too small, or contains invalid characters
```

<a id="sym-1814435"></a>

## FbxBase64Decoder::Decode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxbase64coder.h, строка 39 · prototype

```
int FbxBase64Decoder::Decode(const char * pInBuffer,void * pOutBuffer,int pOutSize)
```

Комментарий исходника

```
Decodes the input buffer.
\param pInBuffer the input buffer containing Base64 data; its length is computed using strlen().
\param pOutBuffer the destination buffer.
\param pOutSize the capacity of the output buffer in bytes.
\return the number of bytes put in the output buffer.
```

<a id="sym-1814436"></a>

## FbxBase64Encoder::Encode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxbase64coder.h, строка 52 · prototype

```
int FbxBase64Encoder::Encode(const void * pInBuffer,int pInSize,void * pOutBuffer,int pOutSize)
```

Комментарий исходника

```
Encodes the input buffer.
\param pInBuffer the input buffer containing data.
\param pInSize the size of the input data in bytes.
\param pOutBuffer the destination buffer, receives data encoded in Base64.
\param pOutSize the capacity of the output buffer in bytes, which should be at least 33% larger than the input buffer size, or 4 bytes whichever is more.
\return the number of bytes put in the output buffer, or -1 if we ran out of room.
```

<a id="sym-1814437"></a>

## FbxBase64Encoder::Encode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxbase64coder.h, строка 59 · prototype

```
int FbxBase64Encoder::Encode(const void * pInBuffer,int pInSize,FbxString & pOutBuffer)
```

Комментарий исходника

```
Encodes the input buffer.
\param pInBuffer the input buffer containing data.
\param pInSize the size of the input data in bytes.
\param pOutBuffer the destination buffer; data is set, not appended.
\return the number of bytes put in the output buffer.
```

<a id="sym-1814438"></a>

## FbxCallback::FBXSDK_ABSTRACT_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 26 · prototype

```
FbxCallback::FBXSDK_ABSTRACT_OBJECT_DECLARE(FbxCallback,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-536)

<a id="sym-1814439"></a>

## FbxCallback::SetDataHint

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 38 · prototype

```
void FbxCallback::SetDataHint(FbxClassId pDataHint)
```

Комментарий исходника

```
Store an identifier of what data is processed. This is just a hint and the callback function may decide to use it or not
to figure out if it can handle the data.
```

<a id="sym-1814440"></a>

## FbxCallback::GetCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 46 · prototype

```
bool FbxCallback::GetCallback(int pId,FbxHandle & pFunction,FbxHandle & pUserData)
```

Комментарий исходника

```
Get the registered callback function pointer and user data.
\param pId Index in the Callback function list.
\param pFunction Callback function pointer
\param pUserData User data pointer associated to the callback function.
\return \c true if the requested data is available, \c false otherwise.
```

<a id="sym-1814441"></a>

## FbxCallback::AddCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 57 · prototype

```
int FbxCallback::AddCallback(FbxHandle pFunction,FbxHandle pUserData=FBXCALLBACK_USERDATA (nullptr))
```

Комментарий исходника

```
Register the callback function and user data.
\param pFunction Callback function address (use FBXCALLBACK_FUNCTION to cast the function pointer to an FbxHandle)
\param pUserData Pointer to user data passed to the Callback function (typically the owner of the function).
\return The index in the Callback functions list or -1 if it failed to add.
\remark Both parameters pointers are shared across FbxCallback objects therefore it is the caller responsability to
        ensure that the pointer remains valid while the object is in scope.
\remark Trying to re-add the same function will fail and the internal lists are left untouched.
```

<a id="sym-1814442"></a>

## FbxCallback::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 68 · prototype

```
void FbxCallback::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814443"></a>

## FbxCallback::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 69 · prototype

```
void FbxCallback::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814444"></a>

## FbxEmbeddedFileCallback::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 168 · prototype

```
FbxEmbeddedFileCallback::FBXSDK_OBJECT_DECLARE(FbxEmbeddedFileCallback,FbxCallback)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1814445"></a>

## FbxEmbeddedFileCallback::RegisterReadFunction

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 192 · prototype

```
int FbxEmbeddedFileCallback::RegisterReadFunction(ReadCBFunction pFunction,void * pUserData=nullptr)
```

Комментарий исходника

```
Register the Read callback function.
\param pFunction The callback function.
\param pUserData Pointer to the callback owner.
\return The index in the Callback functions list or -1 if it failed to register.
\remark If a function is already registered, \c pFunction will take its place.
\remark If \c pFunction is null, the function will fail.
```

<a id="sym-1814446"></a>

## FbxEmbeddedFileCallback::Trigger

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 201 · prototype

```
FbxCallback::State FbxEmbeddedFileCallback::Trigger(const char * pFileName,const void * pFileBuffer,size_t pSizeInBytes)
```

Комментарий исходника

```
Call the registered Read callback function passing the appropriated arguments.
Just before calling this function, the FBX SDK sets the DataHint with the classId of the processed object
(typically an FbxVideo or FbxAudio ClassId). This trigger is called when extracting embedded data from the FBX file.
\return The \c ReadCBFunction return value or \c eFailure if the callback function has not been set in this object.
\remark If the \c ReadCBFunction returns eNotHandled, the FBX SDK will behave the same as if no callback is
        specified and extracts the embedded data to a file on disk.
```

<a id="sym-1814447"></a>

## FbxEmbeddedFileCallback::RegisterWriteFunction

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 227 · prototype

```
int FbxEmbeddedFileCallback::RegisterWriteFunction(WriteCBFunction pFunction,void * pUserData=nullptr)
```

Комментарий исходника

```
Register the Write callback function.
\param pFunction The callback function.
\param pUserData Pointer to the callback owner.
\return The index in the Callback functions list or -1 if it failed to register.
\remark If a function is already registered, \c pFunction will take its place.
\remark If \c pFunction is null, the function will fail.
```

<a id="sym-1814448"></a>

## FbxEmbeddedFileCallback::Trigger

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 236 · prototype

```
FbxCallback::State FbxEmbeddedFileCallback::Trigger(const char * pFileName,const void ** pFileBuffer,size_t * pSizeInBytes)
```

Комментарий исходника

```
Call the registered Write callback function passing the appropriated arguments.
Just before calling this function, the FBX SDK sets the DataHint with the classId of the container object
(for example, an FbxVideo for a bitmap buffer). This trigger is called when embedding data to an FBX file.
\return The \c WriteCBFunction return value or \c eFailure if the callback function has not been set in this object.
\remark If the \c WriteCBFunction returns eNotHandled, the FBX SDK will behave the same as if no callback is
        specified and reads the data to embed from the file on disk.
```

<a id="sym-1814449"></a>

## FbxEmbeddedFileCallback::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 243 · prototype

```
void FbxEmbeddedFileCallback::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814450"></a>

## FbxEmbeddedFileCallback::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxcallbacks.h, строка 248 · prototype

```
FbxObject & FbxEmbeddedFileCallback::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814451"></a>

## FbxExporter::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 92 · prototype

```
FbxExporter::FBXSDK_OBJECT_DECLARE(FbxExporter,FbxIOBase)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1814452"></a>

## FbxExporter::Initialize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 108 · prototype

```
bool FbxExporter::Initialize(const char * pFileName,int pFileFormat=-1,FbxIOSettings * pIOSettings=NULL)
```

Комментарий исходника

```
Initialize object.
\param pFileName     Name of file to access.
\param pFileFormat   file format identifier User does not need to specify it by default.
if not specified, plugin will detect the file format according to file suffix automatically.
\param pIOSettings   client IOSettings, if not specified, a default IOSettings will be created
\return              \c true on success, \c false otherwise.
\remarks             To identify the error that occurred, inspect the status object accessed 
                     using the GetStatus() function.
```

<a id="sym-1814453"></a>

## FbxExporter::Initialize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 120 · prototype

```
bool FbxExporter::Initialize(FbxStream * pStream,void * pStreamData=NULL,int pFileFormat=-1,FbxIOSettings * pIOSettings=NULL)
```

Комментарий исходника

```
Initialize object.
\param pStream       stream to access.
\param pStreamData   user-defined stream data.
\param pFileFormat   file format identifier User does not need to specify it by default.
if not specified, plugin will request the file format from the stream.
\param pIOSettings   client IOSettings, if not specified, a default IOSettings will be created
\return              \c true on success, \c false otherwise.
\remarks             To identify the error that occurred, inspect the status object accessed 
                     using the GetStatus() function.
```

<a id="sym-1814454"></a>

## FbxExporter::GetExportOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 125 · prototype

```
bool FbxExporter::GetExportOptions()
```

Комментарий исходника

```
Setup file export options settings.
\return \c true on success, \c false otherwise.
```

<a id="sym-1814455"></a>

## FbxExporter::GetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 130 · prototype

```
FbxIOSettings * FbxExporter::GetIOSettings()
```

Комментарий исходника

```
Access to a IOSettings object.
\return The pointer to IOSettings or \c NULL \c if the object has not been allocated.
```

<a id="sym-1814456"></a>

## FbxExporter::SetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 135 · prototype

```
void FbxExporter::SetIOSettings(FbxIOSettings * pIOSettings)
```

Комментарий исходника

```
Set the IOSettings pointer
\param pIOSettings  Pointer on a FbxIOSettings object.
```

<a id="sym-1814457"></a>

## FbxExporter::Export

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 146 · prototype

```
bool FbxExporter::Export(FbxDocument * pDocument,bool pNonBlocking=false)
```

Комментарий исходника

```
Export the document to the currently created file.
\param pDocument          Document to export.
\param pNonBlocking       If true, the export process will be executed in a new thread, allowing it to be non-blocking.
To determine if the export finished, refer to the function IsExporting().
\return                   \c true on success, \c false otherwise.
\remarks                  To identify the error that occurred, inspect the status object accessed 
                          using the GetStatus() function.
```

<a id="sym-1814458"></a>

## FbxExporter::IsExporting

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 157 · prototype

```
bool FbxExporter::IsExporting(bool & pExportResult)
```

Комментарий исходника

```
Check if the exporter is currently exporting.
\param pExportResult  This parameter, after the export finished, will contain the result of the export success or failure.
\return               Return true if the exporter is currently exporting.
\remarks              This function will always return false if Export() was called with pNonBlocking set to false.
                      This function should be used only in the context of pNonBlocking set to true.
                      It is very important to periodically check if the export finished using this function,
                      since it will also free up the thread's allocations when its done.
```

<a id="sym-1814459"></a>

## FbxExporter::GetProgress

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 164 · prototype

```
float FbxExporter::GetProgress(FbxString * pStatus=NULL)
```

Комментарий исходника

```
Get the progress status in non-blocking mode.
\param pStatus Optional current status string.
\return Percentage of the finished workload.
```

<a id="sym-1814460"></a>

## FbxExporter::SetProgressCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 170 · prototype

```
void FbxExporter::SetProgressCallback(FbxProgressCallback pCallback,void * pArgs=NULL)
```

Комментарий исходника

```
Register a callback function for progress reporting in single thread mode.
\param pCallback Pointer of the callback function.
\param pArgs Pointer to the arguments passed to the callback function.
```

<a id="sym-1814461"></a>

## FbxExporter::SetEmbeddedFileWriteCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 179 · prototype

```
void FbxExporter::SetEmbeddedFileWriteCallback(FbxEmbeddedFileCallback * pCallback)
```

Комментарий исходника

```
Register a callback object for reading embedded data.
\param pCallback Pointer to the callback object.
\remark The FbxEmbeddefFileCallback object can have the Mode and DataHint members changed
        by the FBX SDK, however the callback function and the user data pointers are guaranteed
        to remain unaffected therefore they must be properly configured during the object creation.
\remark This function must be called after the FbxExporter::Initialize().
```

<a id="sym-1814462"></a>

## FbxExporter::GetEmbeddedFileWriteCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 183 · prototype

```
FbxEmbeddedFileCallback * FbxExporter::GetEmbeddedFileWriteCallback()
```

Комментарий исходника

```
Retrieve the currently registered FbxEmbeddedFileCallback object.
```

<a id="sym-1814463"></a>

## FbxExporter::GetFileFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 193 · prototype

```
int FbxExporter::GetFileFormat()
```

Комментарий исходника

```
Get the format of the exported file.
\return     File format identifier.
```

<a id="sym-1814464"></a>

## FbxExporter::IsFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 197 · prototype

```
bool FbxExporter::IsFBX()
```

Комментарий исходника

```
Return \c true if the file format is a recognized FBX format.
```

<a id="sym-1814465"></a>

## FbxExporter::GetCurrentWritableVersions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 217 · prototype

```
char const * const * FbxExporter::GetCurrentWritableVersions()
```

Комментарий исходника

```
Get the list of writable versions for the current file format.
\return \c NULL or a null terminated array of strings.
\remarks the strings returned match the writers registered for the current format. 
The array items can be retrieved with the following code:
\code
  char const* const* lWV = lExporter->GetCurrentWritableVersions();
  if (lWV)
  {
      int i = 0;
      while (lWV[i] != NULL)
      {
          printf("fmt = %s\n", lWV[i]);
          i++;
      }
  }
\endcode
```

<a id="sym-1814466"></a>

## FbxExporter::SetFileExportVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 224 · prototype

```
bool FbxExporter::SetFileExportVersion(FbxString pVersion,FbxSceneRenamer::ERenamingMode pRenamingMode=FbxSceneRenamer::eNone)
```

Комментарий исходника

```
Set file version for a given file format.
\param pVersion String description of the file format.
\param pRenamingMode Renaming mode.
\return \c true if mode is set correctly
```

<a id="sym-1814467"></a>

## FbxExporter::SetResamplingRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 229 · function

```
void FbxExporter::SetResamplingRate(double pResamplingRate)
```

Выполняет присваивание mResamplingRate из pResamplingRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–229

```
229 Записывает в mResamplingRate значение pResamplingRate
```

<a id="sym-1814468"></a>

## FbxExporter::SetDefaultRenderResolution

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 243 · prototype

```
void FbxExporter::SetDefaultRenderResolution(FbxString pCamName,FbxString pResolutionMode,double pW,double pH)
```

Комментарий исходника

```
Set the default rendering resolution.
\param pCamName            name of the camera.
\param pResolutionMode     resolution mode.
\param pW                  width.
\param pH                  height.
\remark These values are ignored when exporting to FBX 7.x and higher. With FBX version 6.x and lower, 
        the HeaderInfo is still accessible for legacy reasons and any other custom writers. For FBX filles,
        these values are used by the FBX QuickTime plug-in (obsolete now) to help it get the window size 
        without loading the whole file. The information contained in the FbxIOFileHeaderInfo is a duplicate
        of AspectRatioMode, AspectWidth and AspectHeight properties defined in the FbxCamera class. 
        Retrieveing the FileHeaderInfo starting from FBX 7.x will always return the uninitialized structure.
```

<a id="sym-1814469"></a>

## FbxExporter::GetFileHeaderInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 248 · prototype

```
FbxIOFileHeaderInfo * FbxExporter::GetFileHeaderInfo()
```

Комментарий исходника

```
Get the complete file header information.
\return		valid pointer to the complete header information
```

<a id="sym-1814470"></a>

## FbxExporter::TCSetDefinition

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 255 · prototype

```
void FbxExporter::TCSetDefinition(int pType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814471"></a>

## FbxExporter::GetExportOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 256 · prototype

```
bool FbxExporter::GetExportOptions(FbxIO * pFbxObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814472"></a>

## FbxExporter::Export

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 257 · prototype

```
bool FbxExporter::Export(FbxDocument * pDocument,FbxIO * pFbxObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814473"></a>

## FbxExporter::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 260 · prototype

```
void FbxExporter::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814474"></a>

## FbxExporter::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 261 · prototype

```
void FbxExporter::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814475"></a>

## FbxExporter::SetOrCreateIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 262 · prototype

```
void FbxExporter::SetOrCreateIOSettings(FbxIOSettings * pIOSettings,bool pAllowNULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814476"></a>

## FbxExporter::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 264 · prototype

```
void FbxExporter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814477"></a>

## FbxExporter::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 265 · prototype

```
bool FbxExporter::FileCreate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814478"></a>

## FbxExporter::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 266 · prototype

```
void FbxExporter::FileClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814479"></a>

## FbxExporter::ExportProcess

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 269 · prototype

```
bool FbxExporter::ExportProcess(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814480"></a>

## FbxEventPreExport::FBXSDK_EVENT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 297 · prototype

```
FbxEventPreExport::FBXSDK_EVENT_DECLARE(FbxEventPreExport)
```

[Одноимённые определения макроса](macros.md#macro-538)

<a id="sym-1814481"></a>

## FbxEventPreExport::FbxEventPreExport

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 300 · function

```
FbxEventPreExport::FbxEventPreExport(FbxDocument * pDocument)
```

AST · строки 300–300

```
300 Инициализирует — : mDocument(pDocument)
300 Пустое тело функции.
```

<a id="sym-1814482"></a>

## FbxEventPostExport::FBXSDK_EVENT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 309 · prototype

```
FbxEventPostExport::FBXSDK_EVENT_DECLARE(FbxEventPostExport)
```

[Одноимённые определения макроса](macros.md#macro-538)

<a id="sym-1814483"></a>

## FbxEventPostExport::FbxEventPostExport

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexporter.h, строка 312 · function

```
FbxEventPostExport::FbxEventPostExport(FbxDocument * pDocument)
```

AST · строки 312–312

```
312 Инициализирует — : mDocument(pDocument)
312 Пустое тело функции.
```

<a id="sym-1814484"></a>

## FbxEventReferencedDocument::FBXSDK_EVENT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 38 · prototype

```
FbxEventReferencedDocument::FBXSDK_EVENT_DECLARE(FbxEventReferencedDocument)
```

[Одноимённые определения макроса](macros.md#macro-538)

<a id="sym-1814485"></a>

## FbxEventReferencedDocument::FbxEventReferencedDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 40 · function

```
FbxEventReferencedDocument::FbxEventReferencedDocument()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1814486"></a>

## FbxExternalDocRefListener::FbxExternalDocRefListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 65 · prototype

```
FbxExternalDocRefListener::FbxExternalDocRefListener(FbxManager & pManager,const FbxString & pDocFilePath)
```

Комментарий исходника

```
Constructor. 
\param pManager
\param pDocFilePath
\remarks Keep a reference to the SDK and the path of the document
to be able to resolve relative paths.
```

<a id="sym-1814487"></a>

## FbxExternalDocRefListener::~FbxExternalDocRefListener

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 66 · prototype

```
FbxExternalDocRefListener::~FbxExternalDocRefListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814488"></a>

## FbxExternalDocRefListener::SetDocumentFilePath

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 72 · prototype

```
void FbxExternalDocRefListener::SetDocumentFilePath(const FbxString & pDocFilePath)
```

Комментарий исходника

```
Set the document file path used to resolve documents. 
\param pDocFilePath
\remarks Allows re-using the same instance for multiple document loadings.
```

<a id="sym-1814489"></a>

## FbxExternalDocRefListener::AreAllExternalDocumentsStillValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 78 · prototype

```
bool FbxExternalDocRefListener::AreAllExternalDocumentsStillValid() const
```

Комментарий исходника

```
Verify that all documents that were previously loaded in a previous
load session are still valid.
\return \c true if all documents are still valid, \c false otherwise.
```

<a id="sym-1814490"></a>

## FbxExternalDocRefListener::WereAllExternalDocumentsValid

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 85 · prototype

```
bool FbxExternalDocRefListener::WereAllExternalDocumentsValid() const
```

Комментарий исходника

```
Verify that all documents that were referred to didn't change. 
\return \c true if all documents didn't change, \c false otherwise.
\remarks This function should be called if at posteriori check is desired.
```

<a id="sym-1814491"></a>

## FbxExternalDocRefListener::UnloadExternalDocuments

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 89 · prototype

```
void FbxExternalDocRefListener::UnloadExternalDocuments()
```

Комментарий исходника

```
Unload all documents that were loaded through this event handler.
```

<a id="sym-1814492"></a>

## FbxExternalDocRefListener::HandleEvent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 110 · prototype

```
void FbxExternalDocRefListener::HandleEvent(const FbxEventReferencedDocument * pEvent)
```

Комментарий исходника

```
External document reference event handler. 
\param pEvent
\remarks    Operation: calls FindDocument() to find the specified external document
            and if not found calls LoadDocument() either directly,
            if it has not parent, or via ConnectToParentLibrary().
            If its parent cannot be found, it's added to the dangling
            document list (and it is not loaded until it's parent is found).
            After, it tries to resolve dangling documents by calling
            TryConnectingDanglingLibraries().
```

<a id="sym-1814493"></a>

## FbxExternalDocRefListener::MakeFilenameAbsolute

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 117 · prototype

```
FbxString FbxExternalDocRefListener::MakeFilenameAbsolute(const FbxString & pFilename) const
```

Комментарий исходника

```
Turn a relative path to an absolute path using the file path of the original document being loaded.
If the path is already is absolute, it is returned as is.
```

<a id="sym-1814494"></a>

## FbxExternalDocRefListener::FindDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 119 · prototype

```
FbxDocument * FbxExternalDocRefListener::FindDocument(const FbxString & pPathToDoc)
```

Комментарий исходника

```
! Locate a document by its document path.
```

<a id="sym-1814495"></a>

## FbxExternalDocRefListener::LoadDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 121 · prototype

```
FbxDocument * FbxExternalDocRefListener::LoadDocument(FbxObject * pParent,const FbxString & pClassName,const FbxString & pFilename)
```

Комментарий исходника

```
! Load a library, potentially under another library.
```

<a id="sym-1814496"></a>

## FbxExternalDocRefListener::ConnectToParentLibrary

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 123 · prototype

```
bool FbxExternalDocRefListener::ConnectToParentLibrary(const FbxExternalDocumentInfo &)
```

Комментарий исходника

```
! Try to connect a library to its parent given its document path.
```

<a id="sym-1814497"></a>

## FbxExternalDocRefListener::TryConnectingDanglingLibraries

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxexternaldocreflistener.h, строка 125 · prototype

```
void FbxExternalDocRefListener::TryConnectingDanglingLibraries()
```

Комментарий исходника

```
! Try to reconnect dangling libraries that didn't find their parent.
```

<a id="sym-1814498"></a>

## FbxGlobalCameraSettings::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 45 · prototype

```
FbxGlobalCameraSettings::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1814499"></a>

## FbxGlobalCameraSettings::SetDefaultCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 64 · prototype

```
bool FbxGlobalCameraSettings::SetDefaultCamera(const char * pCameraName,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Sets the default camera.
\param pCameraName Name of the default camera.
\param pStatus The FbxStatus object to hold error codes.
\return \c True if camera name is valid, returns \c false if it is not valid.
\remark A valid camera name must be either one of the defined tokens (FBXSDK_CAMERA_PERSPECTIVE, FBXSDK_CAMERA_TOP, FBXSDK_CAMERA_BOTTOM, FBXSDK_CAMERA_FRONT, FBXSDK_CAMERA_BACK,
FBXSDK_CAMERA_RIGHT, FBXSDK_CAMERA_LEFT and FBXSDK_CAMERA_SWITCHER) or the name of a camera that is inserted in the node tree under the scene's root node.
```

<a id="sym-1814500"></a>

## FbxGlobalCameraSettings::GetDefaultCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 68 · prototype

```
const char * FbxGlobalCameraSettings::GetDefaultCamera() const
```

Комментарий исходника

```
Returns the default camera name.
\return The default camera name, or returns an empty string if no camera name has been specified.
```

<a id="sym-1814501"></a>

## FbxGlobalCameraSettings::RestoreDefaultSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 71 · prototype

```
void FbxGlobalCameraSettings::RestoreDefaultSettings()
```

Комментарий исходника

```
! Restores the default settings.
```

<a id="sym-1814502"></a>

## FbxGlobalCameraSettings::SetDefaultViewingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 75 · prototype

```
void FbxGlobalCameraSettings::SetDefaultViewingMode(EViewingMode pViewingMode)
```

Комментарий исходника

```
Sets the default viewing mode.
\param pViewingMode Viewing mode to set(eStandard, eXRay or eModelsOnly).
```

<a id="sym-1814503"></a>

## FbxGlobalCameraSettings::GetDefaultViewingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 79 · prototype

```
EViewingMode FbxGlobalCameraSettings::GetDefaultViewingMode() const
```

Комментарий исходника

```
Returns the default viewing mode.
\return The currently set Viewing mode.
```

<a id="sym-1814504"></a>

## FbxGlobalCameraSettings::CreateProducerCameras

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 87 · prototype

```
void FbxGlobalCameraSettings::CreateProducerCameras()
```

Комментарий исходника

```
Creates the default Producer cameras.
```

<a id="sym-1814505"></a>

## FbxGlobalCameraSettings::DestroyProducerCameras

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 90 · prototype

```
void FbxGlobalCameraSettings::DestroyProducerCameras()
```

Комментарий исходника

```
Destroys the default Producer cameras.
```

<a id="sym-1814506"></a>

## FbxGlobalCameraSettings::IsProducerCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 95 · prototype

```
bool FbxGlobalCameraSettings::IsProducerCamera(FbxCamera * pCamera) const
```

Комментарий исходника

```
Checks if the camera is a Producer camera.
\param pCamera The camera to check.
\return \c True if it is a producer camera, returns \c false if it is not a producer camera.
```

<a id="sym-1814507"></a>

## FbxGlobalCameraSettings::GetCameraProducerPerspective

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 99 · prototype

```
FbxCamera * FbxGlobalCameraSettings::GetCameraProducerPerspective() const
```

Комментарий исходника

```
Returns a reference to the Producer perspective camera.
\return The reference to the internal Perspective camera.
```

<a id="sym-1814508"></a>

## FbxGlobalCameraSettings::GetCameraProducerFront

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 103 · prototype

```
FbxCamera * FbxGlobalCameraSettings::GetCameraProducerFront() const
```

Комментарий исходника

```
Returns a reference to the Producer front camera.
\return The reference to the internal Front camera.
```

<a id="sym-1814509"></a>

## FbxGlobalCameraSettings::GetCameraProducerBack

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 107 · prototype

```
FbxCamera * FbxGlobalCameraSettings::GetCameraProducerBack() const
```

Комментарий исходника

```
Returns a reference to the Producer back camera.
\return The reference to the internal Back camera.
```

<a id="sym-1814510"></a>

## FbxGlobalCameraSettings::GetCameraProducerLeft

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 111 · prototype

```
FbxCamera * FbxGlobalCameraSettings::GetCameraProducerLeft() const
```

Комментарий исходника

```
Returns a reference to the Producer left camera.
\return The reference to the internal Left camera.
```

<a id="sym-1814511"></a>

## FbxGlobalCameraSettings::GetCameraProducerRight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 115 · prototype

```
FbxCamera * FbxGlobalCameraSettings::GetCameraProducerRight() const
```

Комментарий исходника

```
Returns a reference to the Producer right camera.
\return The reference to the internal Right camera.
```

<a id="sym-1814512"></a>

## FbxGlobalCameraSettings::GetCameraProducerTop

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 119 · prototype

```
FbxCamera * FbxGlobalCameraSettings::GetCameraProducerTop() const
```

Комментарий исходника

```
Returns a reference to the Producer top camera.
\return The reference to the internal Top camera.
```

<a id="sym-1814513"></a>

## FbxGlobalCameraSettings::GetCameraProducerBottom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 123 · prototype

```
FbxCamera * FbxGlobalCameraSettings::GetCameraProducerBottom() const
```

Комментарий исходника

```
Returns a reference to the Producer bottom camera.
\return The reference to the internal Bottom camera.
```

<a id="sym-1814514"></a>

## FbxGlobalCameraSettings::GetCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 131 · prototype

```
FbxCameraSwitcher * FbxGlobalCameraSettings::GetCameraSwitcher() const
```

Комментарий исходника

```
Returns the Camera Switcher.
\return A pointer to the Camera Switcher.
\remark This node has a \c FbxNodeAttribute::eCameraSwitcher node attribute type. This node is not saved when there is no camera in the scene. Nodes inserted below are never saved.
Camera indices start at 1. Out of range indices are clamped between 1 and the number of cameras in the scene. The index of a camera refers to its order of appearance when searching
the node tree depth first. If a camera is added or removed after camera indices have been set, the camera indices must be updated. It is easier to set camera indices once every camera
have been set. Camera index keys must be set using constant interpolation to ensure that camera switches occur exactly at key time.
```

<a id="sym-1814515"></a>

## FbxGlobalCameraSettings::SetCameraSwitcher

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 135 · prototype

```
void FbxGlobalCameraSettings::SetCameraSwitcher(FbxCameraSwitcher * pSwitcher)
```

Комментарий исходника

```
Sets the Camera Switcher.
\param pSwitcher The Camera Switcher to be set.
```

<a id="sym-1814516"></a>

## FbxGlobalCameraSettings::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 140 · prototype

```
const FbxGlobalCameraSettings & FbxGlobalCameraSettings::operator =(const FbxGlobalCameraSettings & pGlobalCameraSettings)
```

Комментарий исходника

```
Assignment operator.
\param pGlobalCameraSettings FbxGlobalCameraSettings object assigned to this one.
```

<a id="sym-1814517"></a>

## FbxGlobalCameraSettings::CopyProducerCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 146 · prototype

```
bool FbxGlobalCameraSettings::CopyProducerCamera(const char * pCameraName,const FbxCamera * pCamera,bool pIncludeConnections=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1814518"></a>

## FbxGlobalCameraSettings::FbxGlobalCameraSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 149 · prototype

```
FbxGlobalCameraSettings::FbxGlobalCameraSettings(FbxManager & pManager,FbxScene & pScene)
```

Вхождение вызова · строки 149–149

```
149 В теле другой функции вызывается FbxGlobalCameraSettings(FbxManager& pManager, FbxScene& pScene). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1814519"></a>

## FbxGlobalCameraSettings::~FbxGlobalCameraSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalcamerasettings.h, строка 150 · prototype

```
FbxGlobalCameraSettings::~FbxGlobalCameraSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814520"></a>

## FbxGlobalLightSettings::FBXSDK_FRIEND_NEW

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 34 · prototype

```
FbxGlobalLightSettings::FBXSDK_FRIEND_NEW()
```

[Одноимённые определения макроса](macros.md#macro-540)

<a id="sym-1814521"></a>

## FbxGlobalLightSettings::SetAmbientColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 44 · prototype

```
void FbxGlobalLightSettings::SetAmbientColor(FbxColor pAmbientColor)
```

Комментарий исходника

```
Sets the ambient color.
\param pAmbientColor            The ambient color to set.
\remarks                        The ambient color only use RGB channels.
```

<a id="sym-1814522"></a>

## FbxGlobalLightSettings::GetAmbientColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 49 · prototype

```
FbxColor FbxGlobalLightSettings::GetAmbientColor() const
```

Комментарий исходника

```
Returns the ambient color.
\return                         The ambient color.
```

<a id="sym-1814523"></a>

## FbxGlobalLightSettings::SetFogEnable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 61 · prototype

```
void FbxGlobalLightSettings::SetFogEnable(bool pEnable)
```

Комментарий исходника

```
Activates or disables the fog.
\param pEnable                  Set to \c true to activate the fog option or set to \c false to disable the fog option.
```

<a id="sym-1814524"></a>

## FbxGlobalLightSettings::GetFogEnable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 66 · prototype

```
bool FbxGlobalLightSettings::GetFogEnable() const
```

Комментарий исходника

```
Returns the fog option's current state.
\return                         \c True if fog is activated, returns \c false if fog is disabled.
```

<a id="sym-1814525"></a>

## FbxGlobalLightSettings::SetFogColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 72 · prototype

```
void FbxGlobalLightSettings::SetFogColor(FbxColor pColor)
```

Комментарий исходника

```
Sets the fog color.
\param pColor                   The fog color to be set.
\remarks                        The fog color only uses RGB channels.
```

<a id="sym-1814526"></a>

## FbxGlobalLightSettings::GetFogColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 78 · prototype

```
FbxColor FbxGlobalLightSettings::GetFogColor() const
```

Комментарий исходника

```
Returns the fog color.
\return                         The fog color.
\remarks                        The fog color only uses RGB channels.
```

<a id="sym-1814527"></a>

## FbxGlobalLightSettings::SetFogMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 92 · prototype

```
void FbxGlobalLightSettings::SetFogMode(EFogMode pMode)
```

Комментарий исходника

```
Sets the fog mode.
\param pMode                    The fog type to be set.
```

<a id="sym-1814528"></a>

## FbxGlobalLightSettings::GetFogMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 97 · prototype

```
EFogMode FbxGlobalLightSettings::GetFogMode() const
```

Комментарий исходника

```
Returns the fog mode.
\return                         The currently set fog mode.
```

<a id="sym-1814529"></a>

## FbxGlobalLightSettings::SetFogDensity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 104 · prototype

```
void FbxGlobalLightSettings::SetFogDensity(double pDensity)
```

Комментарий исходника

```
Sets the fog density.
\param pDensity                 The fog density to be set. It can be any double value, however it can
                                happen that other sections of FBX SDK may clamp values to reasonable values.
\remarks                        This function is only used when the fog mode is set to exponential or square root exponential.
```

<a id="sym-1814530"></a>

## FbxGlobalLightSettings::GetFogDensity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 110 · prototype

```
double FbxGlobalLightSettings::GetFogDensity() const
```

Комментарий исходника

```
Returns the fog density.
\return                         The currently set fog density.
\remarks                        This function is only used when the fog mode is set to exponential or square root exponential.
```

<a id="sym-1814531"></a>

## FbxGlobalLightSettings::SetFogStart

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 116 · prototype

```
void FbxGlobalLightSettings::SetFogStart(double pStart)
```

Комментарий исходника

```
Sets the distance from the view where the fog begins.
\param pStart                   Distance where the fog begins.
\remarks                        This function is only used when the fog mode is set to linear. The new value is clamped to fit inside the interval [0, FogEnd()].
```

<a id="sym-1814532"></a>

## FbxGlobalLightSettings::GetFogStart

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 122 · prototype

```
double FbxGlobalLightSettings::GetFogStart() const
```

Комментарий исходника

```
Returns the distance from the view where the fog begins.
\return                         The distance from the view where the fog begins.
\remarks                        This function is only used when the fog mode is set to linear.
```

<a id="sym-1814533"></a>

## FbxGlobalLightSettings::SetFogEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 128 · prototype

```
void FbxGlobalLightSettings::SetFogEnd(double pEnd)
```

Комментарий исходника

```
Sets the distance from the view where the fog ends.
\param pEnd                     Distance where the fog ends.
\remarks                        This function is only used when the fog mode is set to linear. The new value is adjusted to fit within the interval [FogStart(), inf).
```

<a id="sym-1814534"></a>

## FbxGlobalLightSettings::GetFogEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 134 · prototype

```
double FbxGlobalLightSettings::GetFogEnd() const
```

Комментарий исходника

```
Returns the distance from the view where the fog ends.
\return                         The distance from the view where the fog ends.
\remarks                        This function is only used when the fog mode is set to linear.
```

<a id="sym-1814535"></a>

## FbxGlobalLightSettings::ShadowPlane::ShadowPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 150 · prototype

```
FbxGlobalLightSettings::ShadowPlane::ShadowPlane()
```

Комментарий исходника

```
! Default constructor.
```

<a id="sym-1814536"></a>

## FbxGlobalLightSettings::SetShadowEnable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 165 · prototype

```
void FbxGlobalLightSettings::SetShadowEnable(bool pShadowEnable)
```

Комментарий исходника

```
Activates or disables the display of shadow planes.
\param pShadowEnable        Set to \c true to display shadow planes in the scene.
```

<a id="sym-1814537"></a>

## FbxGlobalLightSettings::GetShadowEnable

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 170 · prototype

```
bool FbxGlobalLightSettings::GetShadowEnable() const
```

Комментарий исходника

```
Returns the current state of the shadow enable flag.
\return                     \c True if shadow planes are set to be displayed in the scene.
```

<a id="sym-1814538"></a>

## FbxGlobalLightSettings::SetShadowIntensity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 176 · prototype

```
void FbxGlobalLightSettings::SetShadowIntensity(double pShadowIntensity)
```

Комментарий исходника

```
Sets the shadow intensity that is applied to all shadow planes.
\param pShadowIntensity     Intensity applied to all the shadow planes.
\remarks                    Ranges from 0 to 300.
```

<a id="sym-1814539"></a>

## FbxGlobalLightSettings::GetShadowIntensity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 182 · prototype

```
double FbxGlobalLightSettings::GetShadowIntensity() const
```

Комментарий исходника

```
Returns the shadow intensity applied to all shadow planes.
\return                     The intensity applied to all shadow planes in the scene.
\remarks                    Ranges from 0 to 300.
```

<a id="sym-1814540"></a>

## FbxGlobalLightSettings::GetShadowPlaneCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 187 · prototype

```
int FbxGlobalLightSettings::GetShadowPlaneCount() const
```

Комментарий исходника

```
Returns the number of shadow planes.
\return                     Number of shadow planes.
```

<a id="sym-1814541"></a>

## FbxGlobalLightSettings::GetShadowPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 194 · prototype

```
ShadowPlane * FbxGlobalLightSettings::GetShadowPlane(int pIndex,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Returns a shadow plane at the specified index.
\param pIndex               Shadow plane index.
\param pStatus              The FbxStatus object to hold error codes.
\return                     Pointer the shadow plane, or \c NULL if the index is out of range.
```

<a id="sym-1814542"></a>

## FbxGlobalLightSettings::AddShadowPlane

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 199 · prototype

```
void FbxGlobalLightSettings::AddShadowPlane(ShadowPlane pShadowPlane)
```

Комментарий исходника

```
Adds a shadow plane.
\param pShadowPlane         The shadow plane to be added.
```

<a id="sym-1814543"></a>

## FbxGlobalLightSettings::RemoveAllShadowPlanes

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 202 · prototype

```
void FbxGlobalLightSettings::RemoveAllShadowPlanes()
```

Комментарий исходника

```
! Removes all shadow planes.
```

<a id="sym-1814544"></a>

## FbxGlobalLightSettings::RestoreDefaultSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 207 · prototype

```
void FbxGlobalLightSettings::RestoreDefaultSettings()
```

Комментарий исходника

```
! Restores default settings.
```

<a id="sym-1814545"></a>

## FbxGlobalLightSettings::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 212 · prototype

```
const FbxGlobalLightSettings & FbxGlobalLightSettings::operator =(const FbxGlobalLightSettings & pGlobalLightSettings)
```

Комментарий исходника

```
Assignment operator.
\param pGlobalLightSettings FbxGlobalLightSettings object assigned to this one.
```

<a id="sym-1814546"></a>

## FbxGlobalLightSettings::FbxGlobalLightSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 220 · prototype

```
FbxGlobalLightSettings::FbxGlobalLightSettings()
```

Вхождение вызова · строки 220–220

```
220 В теле другой функции вызывается FbxGlobalLightSettings(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1814547"></a>

## FbxGlobalLightSettings::~FbxGlobalLightSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgloballightsettings.h, строка 221 · prototype

```
FbxGlobalLightSettings::~FbxGlobalLightSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814548"></a>

## FbxGlobalSettings::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 29 · prototype

```
FbxGlobalSettings::FBXSDK_OBJECT_DECLARE(FbxGlobalSettings,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1814549"></a>

## FbxGlobalSettings::SetAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 40 · prototype

```
void FbxGlobalSettings::SetAxisSystem(const FbxAxisSystem & pAxisSystem)
```

Комментарий исходника

```
Sets the scene's coordinate system.
\param pAxisSystem              The coordinate system to set.
```

<a id="sym-1814550"></a>

## FbxGlobalSettings::GetAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 45 · prototype

```
FbxAxisSystem FbxGlobalSettings::GetAxisSystem()
```

Комментарий исходника

```
Returns the scene's current coordinate system.
\return                         The scene's current coordinate system.
```

<a id="sym-1814551"></a>

## FbxGlobalSettings::SetOriginalUpAxis

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 51 · prototype

```
void FbxGlobalSettings::SetOriginalUpAxis(const FbxAxisSystem & pAxisSystem)
```

Комментарий исходника

```
Sets the coordinate system's original Up Axis when the scene is created.
\param pAxisSystem              The coordinate system whose Up Axis is copied.
```

<a id="sym-1814552"></a>

## FbxGlobalSettings::GetOriginalUpAxis

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 56 · prototype

```
int FbxGlobalSettings::GetOriginalUpAxis() const
```

Комментарий исходника

```
Returns the coordinate system's original Up Axis.
\return                         The coordinate system's original Up Axis when the scene is created. 0 is X, 1 is Y, 2 is Z axis.
```

<a id="sym-1814553"></a>

## FbxGlobalSettings::SetSystemUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 67 · prototype

```
void FbxGlobalSettings::SetSystemUnit(const FbxSystemUnit & pOther)
```

Комментарий исходника

```
Sets the unit of measurement used by the system.
\param pOther                   The system unit to set.
```

<a id="sym-1814554"></a>

## FbxGlobalSettings::GetSystemUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 72 · prototype

```
FbxSystemUnit FbxGlobalSettings::GetSystemUnit() const
```

Комментарий исходника

```
Returns the unit of measurement used by the system.
\return                         The unit of measurement used by the system.
```

<a id="sym-1814555"></a>

## FbxGlobalSettings::SetOriginalSystemUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 77 · prototype

```
void FbxGlobalSettings::SetOriginalSystemUnit(const FbxSystemUnit & pOther)
```

Комментарий исходника

```
Sets the original unit of measurement used by the system.
\param pOther                   The original system unit to set.
```

<a id="sym-1814556"></a>

## FbxGlobalSettings::GetOriginalSystemUnit

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 82 · prototype

```
FbxSystemUnit FbxGlobalSettings::GetOriginalSystemUnit() const
```

Комментарий исходника

```
Returns the original unit of measurement used by the system.
\return                         The original unit of measurement used by the system.
```

<a id="sym-1814557"></a>

## FbxGlobalSettings::SetAmbientColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 95 · prototype

```
void FbxGlobalSettings::SetAmbientColor(FbxColor pAmbientColor)
```

Комментарий исходника

```
Sets the ambient color.
\param pAmbientColor            The ambient color to set.
\remarks                        The ambient color only uses the RGB channels.
```

<a id="sym-1814558"></a>

## FbxGlobalSettings::GetAmbientColor

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 100 · prototype

```
FbxColor FbxGlobalSettings::GetAmbientColor() const
```

Комментарий исходника

```
Returns the ambient color.
\return                         The ambient color.
```

<a id="sym-1814559"></a>

## FbxGlobalSettings::SetDefaultCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 115 · prototype

```
bool FbxGlobalSettings::SetDefaultCamera(const char * pCameraName)
```

Комментарий исходника

```
Sets the default camera.
\param pCameraName              Name of the default camera.
\return                         \c true if camera name is valid, returns \c false if the camera does not have a valid name.
\remarks                        A valid camera name can be either one of the defined tokens (FBXSDK_CAMERA_PERSPECTIVE,
                                FBXSDK_CAMERA_TOP, FBXSDK_CAMERA_FRONT, FBXSDK_CAMERA_BACK, FBXSDK_CAMERA_RIGHT, FBXSDK_CAMERA_LEFT and FBXSDK_CAMERA_BOTTOM) or the name
                                of a camera inserted in the node tree under the scene's root node.
```

<a id="sym-1814560"></a>

## FbxGlobalSettings::GetDefaultCamera

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 120 · prototype

```
FbxString FbxGlobalSettings::GetDefaultCamera() const
```

Комментарий исходника

```
Returns the default camera name.
\return                         The default camera name, or an empty string if no camera name has been set.
```

<a id="sym-1814561"></a>

## FbxGlobalSettings::SetTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 130 · prototype

```
void FbxGlobalSettings::SetTimeMode(FbxTime::EMode pTimeMode)
```

Комментарий исходника

```
Sets the time mode.
\param pTimeMode                  One of the defined modes in class FbxTime.
```

<a id="sym-1814562"></a>

## FbxGlobalSettings::GetTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 135 · prototype

```
FbxTime::EMode FbxGlobalSettings::GetTimeMode() const
```

Комментарий исходника

```
Returns the time mode.
\return                           The currently set TimeMode.
```

<a id="sym-1814563"></a>

## FbxGlobalSettings::SetTimeProtocol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 140 · prototype

```
void FbxGlobalSettings::SetTimeProtocol(FbxTime::EProtocol pTimeProtocol)
```

Комментарий исходника

```
Sets the time protocol.
\param pTimeProtocol        One of the defined protocols in FbxTime class.
```

<a id="sym-1814564"></a>

## FbxGlobalSettings::GetTimeProtocol

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 145 · prototype

```
FbxTime::EProtocol FbxGlobalSettings::GetTimeProtocol() const
```

Комментарий исходника

```
Returns the time protocol.
\return                     The currently set time protocol (default FbxTime::eFrameCount).
```

<a id="sym-1814565"></a>

## FbxGlobalSettings::SetSnapOnFrameMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 160 · prototype

```
void FbxGlobalSettings::SetSnapOnFrameMode(ESnapOnFrameMode pSnapOnFrameMode)
```

Комментарий исходника

```
Sets the snap on frame mode.
\param pSnapOnFrameMode     One of the following values: eNoSnap, eSnapOnFrame, ePlayOnFrame, or eSnapAndPlayOnFrame.
```

<a id="sym-1814566"></a>

## FbxGlobalSettings::GetSnapOnFrameMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 165 · prototype

```
ESnapOnFrameMode FbxGlobalSettings::GetSnapOnFrameMode() const
```

Комментарий исходника

```
Returns the snap on frame mode.
\return                     The currently set snap on frame mode (default eNoSnap).
```

<a id="sym-1814567"></a>

## FbxGlobalSettings::SetTimelineDefaultTimeSpan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 170 · prototype

```
void FbxGlobalSettings::SetTimelineDefaultTimeSpan(const FbxTimeSpan & pTimeSpan)
```

Комментарий исходника

```
Sets the default time span of the time line.
\param pTimeSpan                  The default time span of the time line.
```

<a id="sym-1814568"></a>

## FbxGlobalSettings::GetTimelineDefaultTimeSpan

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 175 · prototype

```
void FbxGlobalSettings::GetTimelineDefaultTimeSpan(FbxTimeSpan & pTimeSpan) const
```

Комментарий исходника

```
Returns the default time span of the time line.
\param pTimeSpan                  The default time span of the time line.
```

<a id="sym-1814569"></a>

## FbxGlobalSettings::SetCustomFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 180 · prototype

```
void FbxGlobalSettings::SetCustomFrameRate(double pCustomFrameRate)
```

Комментарий исходника

```
Set custom frame rate.
 This is meaningless if the time mode is not FbxTime::eCustom.
```

<a id="sym-1814570"></a>

## FbxGlobalSettings::GetCustomFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 185 · prototype

```
double FbxGlobalSettings::GetCustomFrameRate() const
```

Комментарий исходника

```
Return frame rate if the time mode is FbxTime::eCustom.
 If the time mode is not FbxTime::eCustom, return -1.
```

<a id="sym-1814571"></a>

## FbxGlobalSettings::TimeMarker::TimeMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 195 · prototype

```
FbxGlobalSettings::TimeMarker::TimeMarker()
```

Комментарий исходника

```
! Default constructor.
```

<a id="sym-1814572"></a>

## FbxGlobalSettings::TimeMarker::TimeMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 200 · prototype

```
FbxGlobalSettings::TimeMarker::TimeMarker(const TimeMarker & pTimeMarker)
```

Комментарий исходника

```
Copy constructor.
\param pTimeMarker      Another time marker copied to this time marker.
```

<a id="sym-1814573"></a>

## FbxGlobalSettings::TimeMarker::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 205 · prototype

```
TimeMarker & FbxGlobalSettings::TimeMarker::operator =(const TimeMarker & pTimeMarker)
```

Комментарий исходника

```
Assignment operator.
\param pTimeMarker      Another time marker assigned to this time marker.
```

<a id="sym-1814574"></a>

## FbxGlobalSettings::GetTimeMarkerCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 220 · prototype

```
int FbxGlobalSettings::GetTimeMarkerCount() const
```

Комментарий исходника

```
Returns the number of time markers.
\return                     The number of time markers.
```

<a id="sym-1814575"></a>

## FbxGlobalSettings::GetTimeMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 227 · prototype

```
TimeMarker FbxGlobalSettings::GetTimeMarker(int pIndex,FbxStatus * pStatus=NULL) const
```

Комментарий исходника

```
Returns the time marker at the given index.
\param pIndex               The time marker index.
\param pStatus              The FbxStatus object to hold error codes.
\return                     A copy of the time marker at the given index, or an empty one if an error occurred.
```

<a id="sym-1814576"></a>

## FbxGlobalSettings::AddTimeMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 233 · prototype

```
void FbxGlobalSettings::AddTimeMarker(const TimeMarker & pTimeMarker,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Adds a time marker.
\param pTimeMarker          The new time marker to be added.
\param pStatus              The FbxStatus object to hold error codes.
```

<a id="sym-1814577"></a>

## FbxGlobalSettings::ReplaceTimeMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 240 · prototype

```
void FbxGlobalSettings::ReplaceTimeMarker(int pIndex,const TimeMarker & pTimeMarker,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Replaces the time marker at the specified index with the new one.
\param pIndex               The time marker index.
\param pTimeMarker          The new time marker.
\param pStatus              The FbxStatus object to hold error codes.
```

<a id="sym-1814578"></a>

## FbxGlobalSettings::RemoveAllTimeMarkers

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 243 · prototype

```
void FbxGlobalSettings::RemoveAllTimeMarkers()
```

Комментарий исходника

```
! Removes all time markers and sets the current time marker index to -1.
```

<a id="sym-1814579"></a>

## FbxGlobalSettings::SetCurrentTimeMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 250 · prototype

```
bool FbxGlobalSettings::SetCurrentTimeMarker(int pIndex,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Sets the index of the current time marker.
\param pIndex               The current time marker index.
\param pStatus              The FbxStatus object to hold error codes.
\return                     \c true if successful, or returns \c false if the index is not valid.
```

<a id="sym-1814580"></a>

## FbxGlobalSettings::GetCurrentTimeMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 255 · prototype

```
int FbxGlobalSettings::GetCurrentTimeMarker() const
```

Комментарий исходника

```
Returns the current time marker index.
\return                     The current time marker index, or -1 if no current time marker has been set.
```

<a id="sym-1814581"></a>

## FbxGlobalSettings::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 262 · prototype

```
FbxObject & FbxGlobalSettings::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814582"></a>

## FbxGlobalSettings::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 290 · prototype

```
void FbxGlobalSettings::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814583"></a>

## FbxGlobalSettings::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 291 · prototype

```
void FbxGlobalSettings::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814584"></a>

## FbxGlobalSettings::AxisSystemToProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 294 · prototype

```
void FbxGlobalSettings::AxisSystemToProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814585"></a>

## FbxGlobalSettings::PropertiesToAxisSystem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 295 · prototype

```
void FbxGlobalSettings::PropertiesToAxisSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814586"></a>

## FbxGlobalSettings::Init

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 297 · prototype

```
void FbxGlobalSettings::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814587"></a>

## FbxGlobalSettings::AddSetTimeMarker

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 306 · prototype

```
void FbxGlobalSettings::AddSetTimeMarker(int pIndex,const TimeMarker & pTimeMarker,FbxStatus * pStatus,bool pAdd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814588"></a>

## FbxTypeOf

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxglobalsettings.h, строка 311 · function

```
EFbxType FbxTypeOf(const FbxTime::EMode &)
```

AST · строки 311–311

```
311 Возвращает eFbxEnum
```

<a id="sym-1814589"></a>

## FbxGobo::FbxGobo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxgobo.h, строка 29 · function

```
FbxGobo::FbxGobo(char * pName)
```

AST · строки 29–32

```
29 Инициализирует — : mName(pName)
31 Пустое тело функции.
```

<a id="sym-1814590"></a>

## FbxImporter::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 93 · prototype

```
FbxImporter::FBXSDK_OBJECT_DECLARE(FbxImporter,FbxIOBase)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1814591"></a>

## FbxImporter::Initialize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 111 · prototype

```
bool FbxImporter::Initialize(const char * pFileName,int pFileFormat=-1,FbxIOSettings * pIOSettings=NULL)
```

Комментарий исходника

```
Initialize object.
\param pFileName          Name of file to access.
\param pFileFormat        file format identifier User does not need to specify it by default.
if not specified, plugin will detect the file format according to file suffix automatically.
\param pIOSettings        client IOSettings, if not specified, a default IOSettings will be created
\return                   \c true on success, \c false otherwise.
\remarks                  To identify the error that occurred, inspect the status object accessed 
                          using the GetStatus() function.
\remarks                  You do not need to give the pFileFormat if the suffix of pFileName is recognized
```

<a id="sym-1814592"></a>

## FbxImporter::Initialize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 124 · prototype

```
bool FbxImporter::Initialize(FbxStream * pStream,void * pStreamData=NULL,const int pFileFormat=-1,FbxIOSettings * pIOSettings=NULL)
```

Комментарий исходника

```
Initialize object.
\param pStream            stream to access.
\param pStreamData        user-defined stream data.
\param pFileFormat        file format identifier User does not need to specify it by default.
if not specified, plugin will request the file format from the stream automatically.
\param pIOSettings        client IOSettings, if not specified, a default IOSettings will be created
\return                   \c true on success, \c false otherwise.
\remarks                  To identify the error that occurred, inspect the status object accessed 
                          using the GetStatus() function.
\remarks                  You do not need to give the pFileFormat if the suffix of pFileName is recognized
```

<a id="sym-1814593"></a>

## FbxImporter::GetFileVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 133 · prototype

```
void FbxImporter::GetFileVersion(int & pMajor,int & pMinor,int & pRevision)
```

Комментарий исходника

```
Get the FBX version number of the FBX file.
FBX version numbers start at 5.0.0.
\param pMajor        Version major number.
\param pMinor        Version minor number.
\param pRevision     Version revision number.
\remarks             This function must be called after FbxImporter::Initialize().
```

<a id="sym-1814594"></a>

## FbxImporter::GetDefaultRenderResolution

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 143 · prototype

```
bool FbxImporter::GetDefaultRenderResolution(FbxString & pCamName,FbxString & pResolutionMode,double & pW,double & pH)
```

Комментарий исходника

```
Get the default rendering resolution if present in the file header.
\param pCamName            Returned name of the camera.
\param pResolutionMode     Returned resolution mode.
\param pW                  Returned width.
\param pH                  Returned height.
\return                    \c true if the default rendering settings are defined in the file, otherwise
                           returns \c false with empty parameters.
```

<a id="sym-1814595"></a>

## FbxImporter::GetFileHeaderInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 148 · prototype

```
FbxIOFileHeaderInfo * FbxImporter::GetFileHeaderInfo()
```

Комментарий исходника

```
Get the complete file header information.
\return		valid pointer to the complete header information
```

<a id="sym-1814596"></a>

## FbxImporter::GetImportOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 165 · prototype

```
bool FbxImporter::GetImportOptions(EStreamOptionsGeneration pStreamOptionsGeneration=eParseFile)
```

Комментарий исходника

```
Read the currently opened file header to retrieve information related to takes.
\param pStreamOptionsGeneration     Stream options identifier.
\return                \c true on success, \c false otherwise.
\remarks                            Caller gets ownership of the returned structure.
```

<a id="sym-1814597"></a>

## FbxImporter::GetImportOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 172 · prototype

```
bool FbxImporter::GetImportOptions(FbxIO * pFbxObject)
```

Комментарий исходника

```
Read the currently opened file header to retrieve information related to takes.
\param pFbxObject     Target FBX file.
\return                \c true on success, \c false otherwise.
\remarks              Caller gets ownership of the returned structure.
```

<a id="sym-1814598"></a>

## FbxImporter::Import

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 185 · prototype

```
bool FbxImporter::Import(FbxDocument * pDocument,bool pNonBlocking=false)
```

Комментарий исходника

```
Import the currently opened file into a scene. 
\param pDocument          Document to fill with file content.
\param pNonBlocking       If true, the import process will be executed in a new thread, allowing it to be non-blocking.
To determine if the import finished, refer to the function IsImporting().
\return                   \c true on success, \c false otherwise.
\remarks                  To identify the error that occurred, inspect the status object accessed 
                          using the GetStatus() function.
                          If the imported file is password protected and the password is not
                          set or wrong, the FbxStatus object access with GetStatus() will be set with
                          FbxStatus::ePasswordError.
```

<a id="sym-1814599"></a>

## FbxImporter::IsImporting

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 196 · prototype

```
bool FbxImporter::IsImporting(bool & pImportResult)
```

Комментарий исходника

```
Check if the importer is currently importing.
\param pImportResult  This parameter, after the import finished, will contain the result of the import success or failure.
\return               Return true if the importer is currently importing.
\remarks              This function will always return false if Import() was called with pNonBlocking set to false.
                      This function should be used only in the context of pNonBlocking set to true.
                      It is very important to periodically check if the import finished using this function,
                      since it will also free up the thread's allocations when its done.
```

<a id="sym-1814600"></a>

## FbxImporter::GetProgress

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 203 · prototype

```
float FbxImporter::GetProgress(FbxString * pStatus=NULL)
```

Комментарий исходника

```
Get the progress status in non-blocking mode.
\param pStatus Optional current status string.
\return Percentage of the finished workload
```

<a id="sym-1814601"></a>

## FbxImporter::SetProgressCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 209 · prototype

```
void FbxImporter::SetProgressCallback(FbxProgressCallback pCallback,void * pArgs=NULL)
```

Комментарий исходника

```
Register a callback function for progress reporting in single thread mode.
\param pCallback Pointer of the callback function.
\param pArgs pointer to the arguments passed to the callback function.
```

<a id="sym-1814602"></a>

## FbxImporter::SetEmbeddingExtractionFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 214 · prototype

```
void FbxImporter::SetEmbeddingExtractionFolder(const char * pExtractFolder)
```

Комментарий исходника

```
Explicitly set the embedding extraction folder. If this is never called, the FBX SDK will determine the best folder to extract embedded files.
\param pExtractFolder The file path name where the embedded files should be extracted.
```

<a id="sym-1814603"></a>

## FbxImporter::GetEmbeddingExtractionFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 218 · prototype

```
const char * FbxImporter::GetEmbeddingExtractionFolder()
```

Комментарий исходника

```
Retrieve the current folder destination where the embedded files will be extracted. This might not be initialized until file I/O is performed.
```

<a id="sym-1814604"></a>

## FbxImporter::SetEmbeddedFileReadCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 227 · prototype

```
void FbxImporter::SetEmbeddedFileReadCallback(FbxEmbeddedFileCallback * pCallback)
```

Комментарий исходника

```
Register a callback object for reading embedded data.
\param pCallback Pointer to the callback object.
\remark The FbxEmbeddefFileCallback object can have the Mode and DataHint members changed
        by the FBX SDK, however the callback function and the user data pointers are guaranteed
        to remain unaffected therefore they must be properly configured during the object creation.
\remark This function must be called after the FbxImporter::Initialize().
```

<a id="sym-1814605"></a>

## FbxImporter::GetEmbeddedFileReadCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 231 · prototype

```
FbxEmbeddedFileCallback * FbxImporter::GetEmbeddedFileReadCallback()
```

Комментарий исходника

```
Retrieve the currently registered FbxEmbeddedFileCallback object.
```

<a id="sym-1814606"></a>

## FbxImporter::GetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 236 · prototype

```
FbxIOSettings * FbxImporter::GetIOSettings()
```

Комментарий исходника

```
Access to a IOSettings object.
\return The pointer to IOSettings or \c NULL \c if the object has not been allocated.
```

<a id="sym-1814607"></a>

## FbxImporter::SetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 241 · prototype

```
void FbxImporter::SetIOSettings(FbxIOSettings * pIOSettings)
```

Комментарий исходника

```
Set the IOSettings pointer
\param pIOSettings Point to a FbxIOSettings object.
```

<a id="sym-1814608"></a>

## FbxImporter::SetPassword

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 247 · prototype

```
void FbxImporter::SetPassword(char * pPassword)
```

Комментарий исходника

```
Set the password.
All subsequently imported files are opened with the given password.
\param pPassword     Password string.
```

<a id="sym-1814609"></a>

## FbxImporter::GetAnimStackCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 259 · prototype

```
int FbxImporter::GetAnimStackCount()
```

Комментарий исходника

```
Get the number of available animation stacks in the file.
\return      Number of animation stacks.
\remarks     This function must be called after FbxImporter::Initialize().
```

<a id="sym-1814610"></a>

## FbxImporter::GetTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 267 · prototype

```
FbxTakeInfo * FbxImporter::GetTakeInfo(int pIndex)
```

Комментарий исходника

```
Get the take information about an available take.
Use the returned reference to a FbxTakeInfo object to set whether the indexed take is imported.
\param pIndex     Index of the requested take.
\return           Take information or \c NULL if function failed.
\remarks          This function must be called after FbxImporter::Initialize().
```

<a id="sym-1814611"></a>

## FbxImporter::GetActiveAnimStackName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 273 · prototype

```
FbxString FbxImporter::GetActiveAnimStackName()
```

Комментарий исходника

```
Return the active animation stack name.
\return     Active animation stack name if there is one, otherwise returns an empty string.
\remarks    This function must be called after FbxImporter::Initialize().
```

<a id="sym-1814612"></a>

## FbxImporter::GetSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 286 · prototype

```
FbxDocumentInfo * FbxImporter::GetSceneInfo()
```

Комментарий исходника

```
Get the scene info.
\return     Pointer to the scene info or \c NULL if no scene information
            is available in the file.
```

<a id="sym-1814613"></a>

## FbxImporter::GetFileFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 302 · prototype

```
int FbxImporter::GetFileFormat()
```

Комментарий исходника

```
Returns the index of the reader (FbxReader) associated with the file format. 
This index is considered the identifier of the file format. 
The array of registered readers can't be retrieved. 
\return Index of the registered FbxReader associated with the file format. 
If no reader found return -1.
\remarks According to the number of readers registered this value can change 
for the same reader between SDK Manager instantiations.
```

<a id="sym-1814614"></a>

## FbxImporter::IsFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 306 · prototype

```
bool FbxImporter::IsFBX()
```

Комментарий исходника

```
\return     \c true if the file format is a recognized FBX format.
```

<a id="sym-1814615"></a>

## FbxImporter::GetFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 313 · prototype

```
FbxFile * FbxImporter::GetFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814616"></a>

## FbxImporter::GetStream

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 314 · prototype

```
FbxStream * FbxImporter::GetStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814617"></a>

## FbxImporter::GetStreamData

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 315 · prototype

```
void * FbxImporter::GetStreamData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814618"></a>

## FbxImporter::ParseForGlobalSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 317 · prototype

```
void FbxImporter::ParseForGlobalSettings(bool pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814619"></a>

## FbxImporter::ParseForStatistics

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 318 · prototype

```
void FbxImporter::ParseForStatistics(bool pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814620"></a>

## FbxImporter::GetAxisInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 319 · prototype

```
bool FbxImporter::GetAxisInfo(FbxAxisSystem * pAxisSystem,FbxSystemUnit * pSystemUnits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814621"></a>

## FbxImporter::GetStatistics

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 320 · prototype

```
bool FbxImporter::GetStatistics(FbxStatistics * pStatistics)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814622"></a>

## FbxImporter::GetFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 321 · prototype

```
bool FbxImporter::GetFrameRate(FbxTime::EMode & pTimeMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814623"></a>

## FbxImporter::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 324 · prototype

```
void FbxImporter::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814624"></a>

## FbxImporter::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 325 · prototype

```
void FbxImporter::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814625"></a>

## FbxImporter::SetOrCreateIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 326 · prototype

```
void FbxImporter::SetOrCreateIOSettings(FbxIOSettings * pIOSettings,bool pAllowNULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814626"></a>

## FbxImporter::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 328 · prototype

```
void FbxImporter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814627"></a>

## FbxImporter::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 329 · prototype

```
bool FbxImporter::FileOpen(FbxFile * pFile=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814628"></a>

## FbxImporter::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 330 · prototype

```
bool FbxImporter::FileOpen(FbxStream * pStream,void * pStreamData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814629"></a>

## FbxImporter::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 331 · prototype

```
void FbxImporter::FileClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814630"></a>

## FbxImporter::GetImportOptionsInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 333 · prototype

```
void FbxImporter::GetImportOptionsInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814631"></a>

## FbxImporter::IsNativeExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 334 · prototype

```
bool FbxImporter::IsNativeExtension()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814632"></a>

## FbxImporter::Initialize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 338 · prototype

```
bool FbxImporter::Initialize(FbxFile * pFile,const int pFileFormat=-1,FbxIOSettings * pIOSettings=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814633"></a>

## FbxImporter::Import

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 339 · prototype

```
bool FbxImporter::Import(FbxDocument * pDocument,FbxIO * pFbxObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814634"></a>

## FbxImporter::ImportProcess

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 342 · prototype

```
bool FbxImporter::ImportProcess(FbxDocument * pDocument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814635"></a>

## FbxEventPreImport::FBXSDK_EVENT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 388 · prototype

```
FbxEventPreImport::FBXSDK_EVENT_DECLARE(FbxEventPreImport)
```

[Одноимённые определения макроса](macros.md#macro-538)

<a id="sym-1814636"></a>

## FbxEventPreImport::FbxEventPreImport

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 390 · function

```
FbxEventPreImport::FbxEventPreImport(FbxDocument * pDocument)
```

AST · строки 390–390

```
390 Инициализирует — : mDocument(pDocument)
390 Пустое тело функции.
```

<a id="sym-1814637"></a>

## FbxEventPostImport::FBXSDK_EVENT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 399 · prototype

```
FbxEventPostImport::FBXSDK_EVENT_DECLARE(FbxEventPostImport)
```

[Одноимённые определения макроса](macros.md#macro-538)

<a id="sym-1814638"></a>

## FbxEventPostImport::FbxEventPostImport

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbximporter.h, строка 401 · function

```
FbxEventPostImport::FbxEventPostImport(FbxDocument * pDocument)
```

AST · строки 401–401

```
401 Инициализирует — : mDocument(pDocument)
401 Пустое тело функции.
```

<a id="sym-1814639"></a>

## FbxIOBase::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiobase.h, строка 30 · prototype

```
FbxIOBase::FBXSDK_OBJECT_DECLARE(FbxIOBase,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1814640"></a>

## FbxIOBase::Initialize

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiobase.h, строка 40 · prototype

```
bool FbxIOBase::Initialize(const char * pFileName,int pFileFormat=-1,FbxIOSettings * pIOSettings=NULL)
```

Комментарий исходника

```
Initializes the object.
\param pFileName     The name of the file to access.
\param pFileFormat   Unused in this class implementation.
\param pIOSettings   Unused in this class implementation.
\return              \c True if successful, returns \c False otherwise.
\remarks             To identify the error, inspect \e mStatus.
```

<a id="sym-1814641"></a>

## FbxIOBase::GetFileName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiobase.h, строка 45 · prototype

```
FbxString FbxIOBase::GetFileName()
```

Комментарий исходника

```
Returns the file name.
\return     The file name or an empty string if no filename has been set.
```

<a id="sym-1814642"></a>

## FbxIOBase::GetStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiobase.h, строка 48 · function

```
FbxStatus & FbxIOBase::GetStatus()
```

Границы Ctags · строки 48–48

```
48 Возвращает mStatus
```

<a id="sym-1814643"></a>

## FbxIOBase::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiobase.h, строка 55 · prototype

```
void FbxIOBase::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814644"></a>

## FbxIOBase::DetectReaderFileFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiobase.h, строка 57 · prototype

```
int FbxIOBase::DetectReaderFileFormat(const char * pFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814645"></a>

## FbxIOBase::DetectWriterFileFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiobase.h, строка 58 · prototype

```
int FbxIOBase::DetectWriterFileFormat(const char * pFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814646"></a>

## FbxIOPluginRegistry::FbxIOPluginRegistry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 43 · prototype

```
FbxIOPluginRegistry::FbxIOPluginRegistry()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1814647"></a>

## FbxIOPluginRegistry::~FbxIOPluginRegistry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 47 · prototype

```
FbxIOPluginRegistry::~FbxIOPluginRegistry()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1814648"></a>

## FbxIOPluginRegistry::RegisterReader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 56 · prototype

```
void FbxIOPluginRegistry::RegisterReader(const char * pPluginPath,int & pFirstPluginID,int & pRegisteredCount,bool pOverride=false)
```

Комментарий исходника

```
Registers a Reader from a plug-in path.
\param pPluginPath          The plug-in path.
\param pFirstPluginID       Contains the ID of the first plug-in found.
\param pRegisteredCount     Contains the number of registered Readers.
\param pOverride			Override any existing writer that is using the same extension.
```

<a id="sym-1814649"></a>

## FbxIOPluginRegistry::RegisterReader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 70 · prototype

```
void FbxIOPluginRegistry::RegisterReader(FbxReader::CreateFuncType pCreateF,FbxReader::GetInfoFuncType pInfoF,int & pFirstPluginID,int & pRegisteredCount,FbxReader::IOSettingsFillerFuncType pIOSettingsFillerF=NULL,bool pOverride=false)
```

Комментарий исходника

```
Registers a Reader.
\param pCreateF             The function that creates the Reader to be registered.
\param pInfoF               The function that provides information about the Reader file format, such as the file extension and description. 
\param pFirstPluginID       Contains the ID of the first plug-in found.
\param pRegisteredCount     Contains the number of registered Readers.
\param pIOSettingsFillerF   The function that fills the IO settings for the Reader. 
\param pOverride			Override any existing writer that is using the same extension.
```

<a id="sym-1814650"></a>

## FbxIOPluginRegistry::RegisterWriter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 84 · prototype

```
void FbxIOPluginRegistry::RegisterWriter(const char * pPluginPath,int & pFirstPluginID,int & pRegisteredCount,bool pOverride=false)
```

Комментарий исходника

```
Registers a Writer from a plug-in path
\param pPluginPath          The plug-in path.
\param pFirstPluginID       Contains the ID of the first plug-in found.
\param pRegisteredCount     Contains the number of registered Writers.
\param pOverride			Override any existing writer that is using the same extension.
```

<a id="sym-1814651"></a>

## FbxIOPluginRegistry::RegisterWriter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 98 · prototype

```
void FbxIOPluginRegistry::RegisterWriter(FbxWriter::CreateFuncType pCreateF,FbxWriter::GetInfoFuncType pInfoF,int & pFirstPluginID,int & pRegisteredCount,FbxWriter::IOSettingsFillerFuncType pIOSettingsFillerF=NULL,bool pOverride=false)
```

Комментарий исходника

```
Registers a Writer.
\param pCreateF             The function that creates the Writer to be registered. 
\param pInfoF               The function that provides information about the Writer file format, such as the file extension, description and version. 
\param pFirstPluginID       Contains the ID of the first plug-in found.
\param pRegisteredCount     Contains the number of registered Writers.
\param pIOSettingsFillerF   The function that fills the IO settings for the Writer. 
\param pOverride			Override any existing writer that is using the same extension.
```

<a id="sym-1814652"></a>

## FbxIOPluginRegistry::CreateReader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 110 · prototype

```
FbxReader * FbxIOPluginRegistry::CreateReader(FbxManager & pManager,FbxImporter & pImporter,int pPluginID) const
```

Комментарий исходника

```
Creates a Reader.
\param pManager         The SDK Manager where the Reader is created.
\param pImporter        The importer that holds the created Reader.
\param pPluginID        The Reader ID.
```

<a id="sym-1814653"></a>

## FbxIOPluginRegistry::CreateWriter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 119 · prototype

```
FbxWriter * FbxIOPluginRegistry::CreateWriter(FbxManager & pManager,FbxExporter & pExporter,int pPluginID) const
```

Комментарий исходника

```
Creates a Writer.
\param pManager         The SDK Manager where the Writer is created.
\param pExporter        The exporter that holds the created Writer.
\param pPluginID        The Writer ID.
```

<a id="sym-1814654"></a>

## FbxIOPluginRegistry::FindReaderIDByExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 127 · prototype

```
int FbxIOPluginRegistry::FindReaderIDByExtension(const char * pExt) const
```

Комментарий исходника

```
Searches for the Reader ID by the file extension.
\param pExt             The file extension.
\return                 The Reader ID if found, if not found, returns -1
```

<a id="sym-1814655"></a>

## FbxIOPluginRegistry::FindWriterIDByExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 133 · prototype

```
int FbxIOPluginRegistry::FindWriterIDByExtension(const char * pExt) const
```

Комментарий исходника

```
Searches for the Writer ID by the file extension.
\param pExt             The file extension.	  
\return                 The Writer ID if found, if not found, returns -1
```

<a id="sym-1814656"></a>

## FbxIOPluginRegistry::FindReaderIDByDescription

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 139 · prototype

```
int FbxIOPluginRegistry::FindReaderIDByDescription(const char * pDesc) const
```

Комментарий исходника

```
Searches for the Reader ID by the file format description.
\param pDesc            The file format description.	  
\return                 The Reader ID if found, if not found, returns -1
```

<a id="sym-1814657"></a>

## FbxIOPluginRegistry::FindWriterIDByDescription

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 145 · prototype

```
int FbxIOPluginRegistry::FindWriterIDByDescription(const char * pDesc) const
```

Комментарий исходника

```
Searches for the Writer ID by the file format description.
\param pDesc            The file format description.	  
\return                 The Writer ID if found, if not found, returns -1.
```

<a id="sym-1814658"></a>

## FbxIOPluginRegistry::ReaderIsFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 151 · prototype

```
bool FbxIOPluginRegistry::ReaderIsFBX(int pFileFormat) const
```

Комментарий исходника

```
Verifies if the file format of the Reader is FBX.
\param pFileFormat      The file format identifier.
\return                 \c True if the file format of the Reader is FBX, return \c false otherwise..
```

<a id="sym-1814659"></a>

## FbxIOPluginRegistry::WriterIsFBX

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 157 · prototype

```
bool FbxIOPluginRegistry::WriterIsFBX(int pFileFormat) const
```

Комментарий исходника

```
Verifies if the file format of the Writer is FBX.
\param pFileFormat      The file format identifier.
\return                 \c True if the file format of the Writer is FBX, return \c false otherwise.
```

<a id="sym-1814660"></a>

## FbxIOPluginRegistry::ReaderIsGenuine

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 163 · prototype

```
bool FbxIOPluginRegistry::ReaderIsGenuine(int pFileFormat) const
```

Комментарий исходника

```
Verifies if the file format of the Reader is genuine (internal).
\param pFileFormat      The file format identifier.
\return                 \c True if the file format of the Reader is FBX, DXF, 3DS, OBJ and DAE, return \c false otherwise.
```

<a id="sym-1814661"></a>

## FbxIOPluginRegistry::WriterIsGenuine

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 169 · prototype

```
bool FbxIOPluginRegistry::WriterIsGenuine(int pFileFormat) const
```

Комментарий исходника

```
Verifies if the file format of the Writer is genuine (internal).
\param pFileFormat      The file format identifier.
\return                 \c True if the file format of the Writer is FBX, DXF, 3DS, OBJ and DAE, return \c false otherwise.
```

<a id="sym-1814662"></a>

## FbxIOPluginRegistry::GetReaderFormatCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 174 · prototype

```
int FbxIOPluginRegistry::GetReaderFormatCount() const
```

Комментарий исходника

```
Returns the number of file formats that can be imported. 
\return     The number of importable formats.
```

<a id="sym-1814663"></a>

## FbxIOPluginRegistry::GetWriterFormatCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 182 · prototype

```
int FbxIOPluginRegistry::GetWriterFormatCount() const
```

Комментарий исходника

```
Returns the number of file formats that can be exported.
\return      The number of exportable formats.
\remarks     Multiple identifiers for the same format count as 
             different file formats. For example, eFBX_BINARY, eFBX_ASCII and eFBX_ENCRYPTED
             are counted as three separate file formats.
```

<a id="sym-1814664"></a>

## FbxIOPluginRegistry::GetReaderFormatDescription

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 188 · prototype

```
const char * FbxIOPluginRegistry::GetReaderFormatDescription(int pFileFormat) const
```

Комментарий исходника

```
Returns the description of an importable file format.
\param pFileFormat     The file format identifier.
\return                A pointer to the character representation of the description.
```

<a id="sym-1814665"></a>

## FbxIOPluginRegistry::GetWriterFormatDescription

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 194 · prototype

```
const char * FbxIOPluginRegistry::GetWriterFormatDescription(int pFileFormat) const
```

Комментарий исходника

```
Returns the description of an exportable file format.
\param pFileFormat     The file format identifier.
\return                A pointer to the character representation of the description.
```

<a id="sym-1814666"></a>

## FbxIOPluginRegistry::GetReaderFormatExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 200 · prototype

```
const char * FbxIOPluginRegistry::GetReaderFormatExtension(int pFileFormat) const
```

Комментарий исходника

```
Returns an importable file format's file extension.
\param pFileFormat     The file format identifier.
\return                A pointer to the character representation of the file extension.
```

<a id="sym-1814667"></a>

## FbxIOPluginRegistry::GetWriterFormatExtension

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 206 · prototype

```
const char * FbxIOPluginRegistry::GetWriterFormatExtension(int pFileFormat) const
```

Комментарий исходника

```
Returns an exportable file format's file extension.
\param pFileFormat     The file format identifier.
\return                A pointer to the character representation of the file extension.
```

<a id="sym-1814668"></a>

## FbxIOPluginRegistry::GetWritableVersions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 212 · prototype

```
char const * const * FbxIOPluginRegistry::GetWritableVersions(int pFileFormat) const
```

Комментарий исходника

```
Returns a list of the writable file format versions.
\param pFileFormat     The file format identifier.
\return                A pointer to a list of user-readable strings that represent the versions.
```

<a id="sym-1814669"></a>

## FbxIOPluginRegistry::DetectReaderFileFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 224 · prototype

```
bool FbxIOPluginRegistry::DetectReaderFileFormat(const char * pFileName,int & pFileFormat) const
```

Комментарий исходника

```
Detects the import (reader) file format specified for the file.
\param pFileName       The file whose file format is to be determined.
\param pFileFormat     It equals the file format identifier if this function returns \c true. If this function returns \c false, it is unmodified.
\return                \c True if the file has been determined successfully, 
                       returns \c false otherwise.
\remarks               This function attempts to detect the specified file's file format based on the file extension and, 
                       in some cases, its content. This function may not be able to determine all file formats.
                       Use this function as a helper before calling \c SetFileFormat().
\note                  The file must be unlocked (already open) for this function to succeed.
```

<a id="sym-1814670"></a>

## FbxIOPluginRegistry::DetectWriterFileFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 236 · prototype

```
bool FbxIOPluginRegistry::DetectWriterFileFormat(const char * pFileName,int & pFileFormat) const
```

Комментарий исходника

```
Detects the export (writer) file format specified for the file.
\param pFileName       The file whose file format is to be determined.
\param pFileFormat     It equals the file format identifier if this function returns \c true. If this function returns \c false, it is unmodified.
\return                \c True if the file has been determined successfully, 
                       returns \c false otherwise.
\remarks               This function attempts to detect the specified file's file format based on the file extension and, 
                       in some cases, its content. This function may not be able to determine all file formats.
                       Use this function as a helper before calling \c SetFileFormat().
\note                  The file must be unlocked (already open) for this function to succeed.
```

<a id="sym-1814671"></a>

## FbxIOPluginRegistry::GetNativeReaderFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 241 · prototype

```
int FbxIOPluginRegistry::GetNativeReaderFormat()
```

Комментарий исходника

```
Returns the file format of the native Reader.
\return     The ID of the native Reader's file format.
```

<a id="sym-1814672"></a>

## FbxIOPluginRegistry::GetNativeWriterFormat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 246 · prototype

```
int FbxIOPluginRegistry::GetNativeWriterFormat()
```

Комментарий исходника

```
Returns the file format of the native Writer.
\return     The ID of the native Writer's file format.
```

<a id="sym-1814673"></a>

## FbxIOPluginRegistry::FillIOSettingsForReadersRegistered

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 251 · prototype

```
void FbxIOPluginRegistry::FillIOSettingsForReadersRegistered(FbxIOSettings & pIOS)
```

Комментарий исходника

```
Fills the IO Settings for all registered readers.
\param pIOS			   The IO settings to be filled.
```

<a id="sym-1814674"></a>

## FbxIOPluginRegistry::FillIOSettingsForWritersRegistered

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 256 · prototype

```
void FbxIOPluginRegistry::FillIOSettingsForWritersRegistered(FbxIOSettings & pIOS)
```

Комментарий исходника

```
Fills the IO Settings for all registered writers.
\param pIOS			   The IO settings to be filled.
```

<a id="sym-1814675"></a>

## FbxIOPluginRegistry::RegisterInternalIOPlugins

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 264 · prototype

```
void FbxIOPluginRegistry::RegisterInternalIOPlugins()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814676"></a>

## FbxIOPluginRegistry::ReaderPluginEntry::ReaderPluginEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 268 · prototype

```
FbxIOPluginRegistry::ReaderPluginEntry::ReaderPluginEntry(const char * pExtension,const char * pDescription,FbxReader::CreateFuncType pCreatorFunction,int pBaseID,FbxReader::IOSettingsFillerFuncType pIOSettingsFillerFunction=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814677"></a>

## FbxIOPluginRegistry::WriterPluginEntry::WriterPluginEntry

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiopluginregistry.h, строка 282 · prototype

```
FbxIOPluginRegistry::WriterPluginEntry::WriterPluginEntry(const char * pExtension,const char * pDescription,char const * const * pVersions,FbxWriter::CreateFuncType pCreatorFunction,int pBaseID,FbxWriter::IOSettingsFillerFuncType pIOSettingsFillerFunction=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814678"></a>

## FbxIOPropInfo::FbxIOPropInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 50 · prototype

```
FbxIOPropInfo::FbxIOPropInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814679"></a>

## FbxIOPropInfo::~FbxIOPropInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 51 · prototype

```
FbxIOPropInfo::~FbxIOPropInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814680"></a>

## FbxIOInfo::FbxIOInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 64 · prototype

```
FbxIOInfo::FbxIOInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814681"></a>

## FbxIOInfo::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 66 · prototype

```
void FbxIOInfo::Reset(EImpExp pImpExp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814682"></a>

## FbxIOInfo::SetTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 67 · prototype

```
void FbxIOInfo::SetTimeMode(FbxTime::EMode pTimeMode,double pCustomFrameRate=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814683"></a>

## FbxIOInfo::GetTimeMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 68 · function

```
FbxTime::EMode FbxIOInfo::GetTimeMode()
```

AST · строки 68–68

```
68 Возвращает mTimeMode
```

<a id="sym-1814684"></a>

## FbxIOInfo::GetFramePeriod

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 69 · prototype

```
FbxTime FbxIOInfo::GetFramePeriod()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814685"></a>

## FbxIOInfo::SetASFScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 70 · prototype

```
void FbxIOInfo::SetASFScene(FbxObject * pASFScene,bool pASFSceneOwned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814686"></a>

## FbxIOInfo::GetASFScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 71 · function

```
FbxObject * FbxIOInfo::GetASFScene()
```

AST · строки 71–71

```
71 Возвращает mASFScene
```

<a id="sym-1814687"></a>

## FbxIOInfo::Set_IOS

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 72 · function

```
void FbxIOInfo::Set_IOS(FbxIOSettings * pIOS)
```

Выполняет присваивание ios из pIOS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в ios значение pIOS
```

<a id="sym-1814688"></a>

## FbxIOInfo::SetImportExportMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 73 · function

```
void FbxIOInfo::SetImportExportMode(EImpExp pImpExp)
```

Выполняет присваивание mImpExp из pImpExp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в mImpExp значение pImpExp
```

<a id="sym-1814689"></a>

## FbxIOSettings::FBXSDK_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 209 · prototype

```
FbxIOSettings::FBXSDK_OBJECT_DECLARE(FbxIOSettings,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-546)

<a id="sym-1814690"></a>

## FbxIOSettings::AddPropertyGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 231 · prototype

```
FbxProperty FbxIOSettings::AddPropertyGroup(const char * pName,const FbxDataType & pDataType=FbxDataType (),const char * pLabel="")
```

Комментарий исходника

```
Add a property group under the root prop to be a direct child of IOSROOT
\param pName
\param pDataType
\param pLabel
\return a new FbxProperty created
```

<a id="sym-1814691"></a>

## FbxIOSettings::AddPropertyGroup

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 243 · prototype

```
FbxProperty FbxIOSettings::AddPropertyGroup(const FbxProperty & pParentProperty,const char * pName,const FbxDataType & pDataType=FbxDataType (),const char * pLabel="",bool pVisible=true,bool pSavable=true,bool pEnabled=true)
```

Комментарий исходника

```
Add a property group under another parent property
\param pParentProperty
\param pName
\param pDataType
\param pLabel   (optional, used by the UI as widget label)
\param pVisible (used by the UI to show or not that property)
\param pSavable (to enable a read & write to an XML file)
\param pEnabled (used by the widget UI to show enabled or disabled)
\return a new FbxProperty created
```

<a id="sym-1814692"></a>

## FbxIOSettings::AddProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 257 · prototype

```
FbxProperty FbxIOSettings::AddProperty(const FbxProperty & pParentProperty,const char * pName,const FbxDataType & pDataType=FbxDataType (),const char * pLabel="",const void * pValue=NULL,bool pVisible=true,bool pSavable=true,bool pEnabled=true)
```

Комментарий исходника

```
Add a property under another parent property with a value to set
\param pParentProperty
\param pName
\param pDataType
\param pLabel      (optional, used by the UI as widget label)
\param pValue
\param pVisible    (used by the UI to show or not that property)
\param pSavable    (to enable a read & write to an XML file)
\param pEnabled    (used by the widget UI to show enabled or disabled)
\return a new FbxProperty created
```

<a id="sym-1814693"></a>

## FbxIOSettings::AddPropertyMinMax

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 275 · prototype

```
FbxProperty FbxIOSettings::AddPropertyMinMax(const FbxProperty & pParentProperty,const char * pName,const FbxDataType & pDataType=FbxDataType (),const char * pLabel="",const void * pValue=NULL,const double * pMinValue=NULL,const double * pMaxValue=NULL,bool pVisible=true,bool pSavable=true,bool pEnabled=true)
```

Комментарий исходника

```
Add a property under another parent property with a value to set and a min max values
\param pParentProperty
\param pName
\param pDataType
\param pLabel     (optional, used by the UI as widget label)
\param pValue
\param pMinValue
\param pMaxValue
\param pVisible   (used by the UI to show or not that property)
\param pSavable   (to enable a read & write to an XML file)
\param pEnabled   (used by the widget UI to show enabled or disabled)
\return a new FbxProperty created
\remarks Normally used with numeric properties Ex: integer, float, double, etc.
```

<a id="sym-1814694"></a>

## FbxIOSettings::GetProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 286 · prototype

```
FbxProperty FbxIOSettings::GetProperty(const char * pName) const
```

Комментарий исходника

```
Get a property using the full path in the tree ex: "Export|IncludeGrp|Animation"
\param pName
\return a FbxProperty found
\remarks We strongly encourage to use the defined path in kfbxiosettingspath.h
ex: EXP_ANIMATION == "Export|IncludeGrp|Animation"
```

<a id="sym-1814695"></a>

## FbxIOSettings::GetProperty

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 294 · prototype

```
FbxProperty FbxIOSettings::GetProperty(const FbxProperty & pParentProperty,const char * pName) const
```

Комментарий исходника

```
Get a property using a short path found under the parent property.
\param pParentProperty
\param pName
\return a FbxProperty found
\remarks This is a faster way to access a property when the parent is known
```

<a id="sym-1814696"></a>

## FbxIOSettings::GetBoolProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 301 · prototype

```
bool FbxIOSettings::GetBoolProp(const char * pName,bool pDefValue) const
```

Комментарий исходника

```
Get a bool property value using the full path
\param pName
\param pDefValue  Value returned if the property is not found
\return true or false
```

<a id="sym-1814697"></a>

## FbxIOSettings::SetBoolProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 307 · prototype

```
void FbxIOSettings::SetBoolProp(const char * pName,bool pValue)
```

Комментарий исходника

```
set a bool property value using the full path
\param pName
\param pValue
```

<a id="sym-1814698"></a>

## FbxIOSettings::GetDoubleProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 314 · prototype

```
double FbxIOSettings::GetDoubleProp(const char * pName,double pDefValue) const
```

Комментарий исходника

```
Get a double property value using the full path
\param pName
\param pDefValue Value returned if the property is not found
\return a double
```

<a id="sym-1814699"></a>

## FbxIOSettings::SetDoubleProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 320 · prototype

```
void FbxIOSettings::SetDoubleProp(const char * pName,double pValue)
```

Комментарий исходника

```
Set a double property using the full path
\param pName
\param pValue
```

<a id="sym-1814700"></a>

## FbxIOSettings::GetIntProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 327 · prototype

```
int FbxIOSettings::GetIntProp(const char * pName,int pDefValue) const
```

Комментарий исходника

```
Get a int property value using the full path
\param pName
\param pDefValue Value returned if the property is not found
\return a int
```

<a id="sym-1814701"></a>

## FbxIOSettings::SetIntProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 333 · prototype

```
void FbxIOSettings::SetIntProp(const char * pName,int pValue)
```

Комментарий исходника

```
Set a int property value using the full path
\param pName
\param pValue
```

<a id="sym-1814702"></a>

## FbxIOSettings::GetTimeProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 339 · prototype

```
FbxTime FbxIOSettings::GetTimeProp(const char * pName,FbxTime pDefValue) const
```

Комментарий исходника

```
Get a FbxTime property value using the full path
\param pName 
\param pDefValue  Value returned if the property is not found
```

<a id="sym-1814703"></a>

## FbxIOSettings::SetTimeProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 346 · prototype

```
void FbxIOSettings::SetTimeProp(const char * pName,FbxTime pValue)
```

Комментарий исходника

```
Set a FbxTime property value using the full path
\param pName 
\param pValue
\return a FbxTime
```

<a id="sym-1814704"></a>

## FbxIOSettings::GetEnumProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 372 · prototype

```
FbxString FbxIOSettings::GetEnumProp(const char * pName,FbxString pDefValue) const
```

Комментарий исходника

```
Get the FbxString at current index of an enum property using the full path.
\param pName
\param pDefValue Value returned if the property is not found
\return a FbxString
```

<a id="sym-1814705"></a>

## FbxIOSettings::GetEnumProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 379 · prototype

```
int FbxIOSettings::GetEnumProp(const char * pName,int pDefValue) const
```

Комментарий исходника

```
Get the integer at current index of an enum property using the full path.
\param pName
\param pDefValue Value returned if the property is not found
\return a int
```

<a id="sym-1814706"></a>

## FbxIOSettings::GetEnumIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 386 · prototype

```
int FbxIOSettings::GetEnumIndex(const char * pName,FbxString pValue) const
```

Комментарий исходника

```
Get the index of a FbxString from the enum property using the full path.
\param pName
\param pValue Return -1 if the FbxString is not found
\return a int
```

<a id="sym-1814707"></a>

## FbxIOSettings::SetEnumProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 393 · prototype

```
void FbxIOSettings::SetEnumProp(const char * pName,FbxString pValue)
```

Комментарий исходника

```
Set the current index using an existing FbxString of an enum property using the full path.
\param pName
\param pValue
\remarks The current index will not change if the FbxString is not found
```

<a id="sym-1814708"></a>

## FbxIOSettings::SetEnumProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 400 · prototype

```
void FbxIOSettings::SetEnumProp(const char * pName,int pValue)
```

Комментарий исходника

```
Set the current index of an enum property using the full path.
\param pName
\param pValue
\remarks The current index will not change if the pValue is out of bound
```

<a id="sym-1814709"></a>

## FbxIOSettings::RemoveEnumPropValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 409 · prototype

```
void FbxIOSettings::RemoveEnumPropValue(const char * pName,FbxString pValue)
```

Комментарий исходника

```
Remove a pair of FbxString+integer from an enum property.
\param pName
\param pValue The FbxString to find
\remarks The first FbxString found from 0 index will be removed only even 
if the same FbxString exist in other index, if the current index was on the FbxString found
the current index will be set to 0
```

<a id="sym-1814710"></a>

## FbxIOSettings::EmptyEnumProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 414 · prototype

```
void FbxIOSettings::EmptyEnumProp(const char * pName)
```

Комментарий исходника

```
Empty all the FbxString+integer pair of the enum property
\param pName
```

<a id="sym-1814711"></a>

## FbxIOSettings::IsEnumExist

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 421 · prototype

```
bool FbxIOSettings::IsEnumExist(FbxProperty & pProp,const FbxString & enumString) const
```

Комментарий исходника

```
Check if a FbxString is present in the enum property.
\param &pProp a ref to an enum prop
\param &enumString ref to a FbxString to find
\return \c true if found, \c false otherwise.
```

<a id="sym-1814712"></a>

## FbxIOSettings::GetEnumIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 429 · prototype

```
int FbxIOSettings::GetEnumIndex(FbxProperty & pProp,const FbxString & enumString,bool pNoCase=false) const
```

Комментарий исходника

```
Get the enum index of a FbxString
\param &pProp a ref to an enum prop
\param &enumString ref to string to find
\param pNoCase To match case sensitive or not
\return the index found or -1 if not found
```

<a id="sym-1814713"></a>

## FbxIOSettings::SetFlag

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 438 · prototype

```
bool FbxIOSettings::SetFlag(const char * pName,FbxPropertyFlags::EFlags propFlag,bool pValue)
```

Комментарий исходника

```
Set a specific flag value on a property using the full path
\param pName
\param propFlag
\param pValue
\return Always true
```

<a id="sym-1814714"></a>

## FbxIOSettings::GetStringProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 445 · prototype

```
FbxString FbxIOSettings::GetStringProp(const char * pName,FbxString pDefValue) const
```

Комментарий исходника

```
Get a FbxString property value using the full path.
\param pName
\param pDefValue  Value returned if the property is not found
\return The FbxString value
```

<a id="sym-1814715"></a>

## FbxIOSettings::SetStringProp

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 451 · prototype

```
void FbxIOSettings::SetStringProp(const char * pName,FbxString pValue)
```

Комментарий исходника

```
Set a FbxString property value using the full path
\param pName
\param pValue
```

<a id="sym-1814716"></a>

## FbxIOSettings::ReadXMLFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 460 · prototype

```
bool FbxIOSettings::ReadXMLFile(const FbxString & path)
```

Комментарий исходника

```
Load the settings values from an XML file.
\param path The path of the XML file.
\return \c True on success, \c false otherwise.
```

<a id="sym-1814717"></a>

## FbxIOSettings::WriteXMLFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 467 · prototype

```
bool FbxIOSettings::WriteXMLFile(const FbxString & path)
```

Комментарий исходника

```
Write the settings values to an XML file.
\param path The path of the XML file.
\return \c True on success, \c false otherwise.
\remarks The flag of the property must be FbxPropertyFlags::eNotSavable == false
```

<a id="sym-1814718"></a>

## FbxIOSettings::WriteXmlPropToFile

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 475 · prototype

```
bool FbxIOSettings::WriteXmlPropToFile(const FbxString & pFullPath,const FbxString & propPath)
```

Комментарий исходника

```
Write the settings values to an XML file.
\param pFullPath The path of the XML file.
\param propPath a prop Path
\return \c True on success, \c false otherwise.
\remarks To save only a branch of the settings ex: Import branch only
```

<a id="sym-1814719"></a>

## FbxIOSettings::GetPropInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 482 · prototype

```
FbxIOPropInfo * FbxIOSettings::GetPropInfo(FbxProperty & pProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814720"></a>

## FbxIOSettings::GetLanguageLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 485 · prototype

```
FbxString FbxIOSettings::GetLanguageLabel(FbxProperty & pProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814721"></a>

## FbxIOSettings::SetLanguageLabel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 486 · prototype

```
void FbxIOSettings::SetLanguageLabel(FbxProperty & pProp,FbxString & pLabel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814722"></a>

## FbxIOSettings::GetUserMyDocumentDir

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 491 · prototype

```
FbxString FbxIOSettings::GetUserMyDocumentDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814723"></a>

## FbxIOSettings::SetPropVisible

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 492 · prototype

```
void FbxIOSettings::SetPropVisible(FbxProperty & pProp,bool pWithChildren,bool pVisible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814724"></a>

## FbxIOSettings::ReadXmlPropFromMyDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 495 · prototype

```
bool FbxIOSettings::ReadXmlPropFromMyDocument(const FbxString & subDir,const FbxString & filename)
```

Комментарий исходника

```
Read an XML file from MyDocument dir
```

<a id="sym-1814725"></a>

## FbxIOSettings::WriteXmlPropToMyDocument

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 498 · prototype

```
bool FbxIOSettings::WriteXmlPropToMyDocument(const FbxString & subDir,const FbxString & filename,const FbxString & propPath)
```

Комментарий исходника

```
Write property branch to an XML file in MyDocument dir
```

<a id="sym-1814726"></a>

## FbxIOSettings::GetFileMergeDescription

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 500 · prototype

```
const char * FbxIOSettings::GetFileMergeDescription(int pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814727"></a>

## FbxIOSettings::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 571 · prototype

```
void FbxIOSettings::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814728"></a>

## FbxIOSettings::ConstructProperties

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 572 · prototype

```
void FbxIOSettings::ConstructProperties(bool pForceSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814729"></a>

## FbxIOSettings::Destruct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 573 · prototype

```
void FbxIOSettings::Destruct(bool pRecursive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814730"></a>

## FbxIOSettings::AddNewPropInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 576 · prototype

```
void FbxIOSettings::AddNewPropInfo(FbxProperty & pProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814731"></a>

## FbxIOSettings::DeletePropInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 577 · prototype

```
void FbxIOSettings::DeletePropInfo(FbxProperty & pProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814732"></a>

## FbxIOSettings::DeleteAllPropInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxiosettings.h, строка 578 · prototype

```
void FbxIOSettings::DeleteAllPropInfo(FbxProperty & pProp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814733"></a>

## FbxProgress::SetProgressCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 37 · prototype

```
void FbxProgress::SetProgressCallback(FbxProgressCallback pCallback,void * pArgs=NULL)
```

Комментарий исходника

```
Register a callback function for progress reporting in single thread mode.
\param pCallback Pointer of the callback function.
\param pArgs Pointer to the optional arguments passed to the callback function.
```

<a id="sym-1814734"></a>

## FbxProgress::SetTotal

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 42 · prototype

```
void FbxProgress::SetTotal(float pTotal)
```

Комментарий исходника

```
Set the total amount of workload needed to complete the progress.
\param pTotal Total amount of workload.
\remark The default total is 100.0.
```

<a id="sym-1814735"></a>

## FbxProgress::SetThreshold

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 47 · prototype

```
void FbxProgress::SetThreshold(float pThreshold)
```

Комментарий исходника

```
Set the threshold at which the progress callback should be called.
\param pThreshold The threshold value, between 0.0 and 100.0, that triggers the callback.
\remark The default threshold is 1.0, meaning that every 1% the callback is triggered.
```

<a id="sym-1814736"></a>

## FbxProgress::Update

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 53 · prototype

```
void FbxProgress::Update(float pDelta,const char * pStatus=NULL)
```

Комментарий исходника

```
Update current progress with recent workload.
\param pDelta Delta amount of workload progressed so far.
\param pStatus Optional current progress status string.
\remark If a callback is set, it will be called upon caling this function.
```

<a id="sym-1814737"></a>

## FbxProgress::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 56 · prototype

```
void FbxProgress::Reset()
```

Комментарий исходника

```
! Reset the progress status percentage and status string.
```

<a id="sym-1814738"></a>

## FbxProgress::GetProgress

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 61 · prototype

```
float FbxProgress::GetProgress(FbxString * pStatus=NULL)
```

Комментарий исходника

```
Retrieve the progress status.
\param pStatus Optional current progress status string.
\return The current progress percentage.
```

<a id="sym-1814739"></a>

## FbxProgress::Complete

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 65 · prototype

```
void FbxProgress::Complete(const char * pStatus=NULL)
```

Комментарий исходника

```
Set the progress status to completed.
\param pStatus Optional current progress status string.
```

<a id="sym-1814740"></a>

## FbxProgress::Cancel

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 68 · prototype

```
void FbxProgress::Cancel()
```

Комментарий исходника

```
! Cancel this progress.
```

<a id="sym-1814741"></a>

## FbxProgress::IsCanceled

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 71 · function

```
bool FbxProgress::IsCanceled() const
```

AST · строки 71–71

```
71 Возвращает mCanceled
```

<a id="sym-1814742"></a>

## FbxProgress::FbxProgress

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 77 · prototype

```
FbxProgress::FbxProgress()
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается FbxProgress(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1814743"></a>

## FbxProgress::~FbxProgress

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 78 · prototype

```
FbxProgress::~FbxProgress()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814744"></a>

## FbxProgress::Acquire

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 81 · prototype

```
void FbxProgress::Acquire()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814745"></a>

## FbxProgress::Release

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 82 · prototype

```
void FbxProgress::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814746"></a>

## FbxProgress::GetPercent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 83 · prototype

```
float FbxProgress::GetPercent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1814747"></a>

## FbxProgress::ExecuteCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxprogress.h, строка 84 · prototype

```
bool FbxProgress::ExecuteCallback() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1814748"></a>

## FbxReader::FbxReader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 73 · prototype

```
FbxReader::FbxReader(FbxManager & pManager,int pID,FbxStatus & pStatus)
```

Комментарий исходника

```
Constructor.
\param pManager        The FbxManager Object.
\param pID             Id for current reader.
\param pStatus         The FbxStatus object to hold error codes.
```

<a id="sym-1814749"></a>

## FbxReader::~FbxReader

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 77 · prototype

```
FbxReader::~FbxReader()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1814750"></a>

## FbxReader::GetVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 112 · function

```
void FbxReader::GetVersion(int & pMajor,int & pMinor,int & pRevision)
```

AST · строки 112–112

```
112 Записывает в pMajor значение pMinor = pRevision = 0
```

<a id="sym-1814751"></a>

## FbxReader::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 118 · prototype

```
bool FbxReader::FileOpen(char * pFileName)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814752"></a>

## FbxReader::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 125 · prototype

```
bool FbxReader::FileOpen(FbxStream * pStream,void * pStreamData)
```

Употребления имени в той же области · [строка 38](symbols-1814.md#sym-1813810)

Комментарий исходника

```
Opens the stream with default flag
\param pStream       stream to open
\param pStreamData   user-defined stream data
\return				 If the stream opens successfully return \c true, otherwise return \c false.
```

<a id="sym-1814753"></a>

## FbxReader::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 130 · prototype

```
bool FbxReader::FileClose()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814754"></a>

## FbxReader::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 135 · prototype

```
bool FbxReader::IsFileOpen()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814755"></a>

## FbxReader::GetReadOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 141 · prototype

```
bool FbxReader::GetReadOptions(bool pParseFileAsNeeded=true)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814756"></a>

## FbxReader::Read

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 147 · prototype

```
bool FbxReader::Read(FbxDocument * pDocument)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814757"></a>

## FbxReader::PluginReadParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 158 · prototype

```
void FbxReader::PluginReadParameters(FbxObject & pParams)
```

Комментарий исходника

```
Reads extension plug-ins name, version and parameters, so that we can remember if a plug-in was used during export.
This is especially useful for extension plug-ins that modify the scene and also to warn users during import if an
extension plug-in was used that could be missing.
\param pParams The parameters of the extension plug-in. The properties of the objects are used
as the parameters of the extension plug-in.
\remark This function has no implementation in this class. Only sub-class should implement it as needed. For example,
FBX 6 and FBX 7 does implement it.
```

<a id="sym-1814758"></a>

## FbxReader::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 166 · function

```
bool FbxReader::FileOpen(char * pFileName,EFileOpenSpecialFlags)
```

Возвращает результат FileOpen с аргументами pFileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает FileOpen(pFileName)
```

<a id="sym-1814759"></a>

## FbxReader::GetAxisInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 173 · function

```
bool FbxReader::GetAxisInfo(FbxAxisSystem *,FbxSystemUnit *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–173

```
173 Возвращает false
```

<a id="sym-1814760"></a>

## FbxReader::GetStatistics

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 179 · function

```
bool FbxReader::GetStatistics(FbxStatistics *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–179

```
179 Возвращает false
```

<a id="sym-1814761"></a>

## FbxReader::GetFrameRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 187 · function

```
bool FbxReader::GetFrameRate(FbxTime::EMode & pTimeMode)
```

AST · строки 187–187

```
187 Записывает в pTimeMode значение FbxTime::eDefaultMode
187 Возвращает false
```

<a id="sym-1814762"></a>

## FbxReader::GetSceneInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 193 · function

```
FbxDocumentInfo * FbxReader::GetSceneInfo()
```

AST · строки 193–193

```
193 Возвращает NULL
```

<a id="sym-1814763"></a>

## FbxReader::GetTakeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 198 · function

```
FbxArray<FbxTakeInfo * > * FbxReader::GetTakeInfo()
```

AST · строки 198–198

```
198 Возвращает NULL
```

<a id="sym-1814764"></a>

## FbxReader::GetDefaultRenderResolution

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 207 · prototype

```
bool FbxReader::GetDefaultRenderResolution(FbxString & pCamName,FbxString & pResolutionMode,double & pW,double & pH)
```

Комментарий исходника

```
If default camera resolution is OK, returns information about the resolution of the render.
\param pCamName			Default camera name.
\param pResolutionMode	Default resolution mode.
\param pW				Default resolution width.
\param pH				Default resolution height.
\return \c true If default camera resolution is OK, \c false  Otherwise.
```

<a id="sym-1814765"></a>

## FbxReader::IsGenuine

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 213 · prototype

```
bool FbxReader::IsGenuine()
```

Комментарий исходника

```
Judges if the format of the file is was created by an Autodesk plug-in.
An internal (genuine) plug-in is one created by the Autodesk FBX product team.
\return \c true If the file format is internal plug-in , \c false Otherwise.
```

<a id="sym-1814766"></a>

## FbxReader::GetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 219 · prototype

```
FbxIOSettings * FbxReader::GetIOSettings()
```

Комментарий исходника

```
Access to a IOSettings object.
\return A pointer to IOSettings used for this reader or NULL if the object
has not been allocated.
```

<a id="sym-1814767"></a>

## FbxReader::SetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 224 · prototype

```
void FbxReader::SetIOSettings(FbxIOSettings * pIOSettings)
```

Комментарий исходника

```
Set the IOSettings pointer to be used for this reader instance.
\param pIOSettings
```

<a id="sym-1814768"></a>

## FbxReader::SetProgressHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 229 · function

```
void FbxReader::SetProgressHandler(FbxProgress *)
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-1814769"></a>

## FbxReader::SetEmbeddingExtractionFolder

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 231 · function

```
void FbxReader::SetEmbeddingExtractionFolder(const char *)
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-1814770"></a>

## FbxReader::SetEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 233 · function

```
void FbxReader::SetEmbeddedFileCallback(FbxEmbeddedFileCallback *)
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-1814771"></a>

## FbxReader::SupportsStreams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 236 · prototype

```
bool FbxReader::SupportsStreams() const
```

Комментарий исходника

```
Returns true if this reader supports FbxStream I/O. Default value is false.
```

<a id="sym-1814772"></a>

## FbxReader::FileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 242 · prototype

```
bool FbxReader::FileOpen(FbxFile * pFile)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 38](symbols-1814.md#sym-1813810)

<a id="sym-1814773"></a>

## FbxReader::GetStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 244 · function

```
FbxStatus & FbxReader::GetStatus()
```

Границы Ctags · строки 244–244

```
244 Возвращает mStatus
```

<a id="sym-1814774"></a>

## FbxReader::SetDefaultRenderResolution

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 247 · prototype

```
void FbxReader::SetDefaultRenderResolution(const char * pCamName,const char * pResolutionMode,double pW,double pH)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814775"></a>

## FbxReader::PluginsReadBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 249 · prototype

```
void FbxReader::PluginsReadBegin(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814776"></a>

## FbxReader::PluginsRead

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 250 · prototype

```
void FbxReader::PluginsRead(const char * pName,const char * pVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814777"></a>

## FbxReader::PluginsReadEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 251 · prototype

```
void FbxReader::PluginsReadEnd(FbxScene & pScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814778"></a>

## FbxReader::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 253 · function

```
FbxReader & FbxReader::operator =(FbxReader const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 253–253

```
253 Возвращает *this
```

<a id="sym-1814779"></a>

## FbxReader::CheckDuplicateNodeNames

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxreader.h, строка 254 · prototype

```
bool FbxReader::CheckDuplicateNodeNames(FbxNode * pRootNode,FbxString & pDuplicateNodeNameList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814780"></a>

## FbxStatistics::FbxStatistics

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxstatistics.h, строка 67 · prototype

```
FbxStatistics::FbxStatistics()
```

Комментарий исходника

```
\name Constructor and Destructor.
@{
```

<a id="sym-1814781"></a>

## FbxStatistics::~FbxStatistics

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxstatistics.h, строка 68 · prototype

```
FbxStatistics::~FbxStatistics()
```

Реализация для этой записи пока не установлена.

<a id="sym-1814782"></a>

## FbxStatistics::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxstatistics.h, строка 72 · prototype

```
void FbxStatistics::Reset()
```

Комментарий исходника

```
! Reset the statistics.
```

<a id="sym-1814783"></a>

## FbxStatistics::GetNbItems

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxstatistics.h, строка 75 · prototype

```
int FbxStatistics::GetNbItems() const
```

Комментарий исходника

```
! Get the number of items.
```

<a id="sym-1814784"></a>

## FbxStatistics::GetItemPair

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxstatistics.h, строка 83 · prototype

```
bool FbxStatistics::GetItemPair(int pNum,FbxString & pItemName,int & pItemCount) const
```

Комментарий исходника

```
Get the statistics information by pair.
\param pNum	        The index of statistics data to be got.
\param pItemName		Output the item's name.
\param pItemCount		Output the item's count. 
\return				\c True if successful, \c False otherwise.
```

<a id="sym-1814785"></a>

## FbxStatistics::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxstatistics.h, строка 88 · prototype

```
FbxStatistics & FbxStatistics::operator =(const FbxStatistics & pStatistics)
```

Комментарий исходника

```
Assignment operator.
\param pStatistics FbxStatistics assigned to this one.
```

<a id="sym-1814786"></a>

## FbxStatistics::AddItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxstatistics.h, строка 96 · function

```
bool FbxStatistics::AddItem(FbxString &,int)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-1814787"></a>

## FbxStatisticsFbx::AddItem

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxstatisticsfbx.h, строка 30 · function

```
bool FbxStatisticsFbx::AddItem(FbxString & pItemName,int pItemCount)
```

AST · строки 30–35

```
32 Вызывает mItemName.Add( FbxNew< FbxString >(pItemName) )
33 Вызывает mItemCount.Add( pItemCount)
34 Возвращает true
```

<a id="sym-1814788"></a>

## FbxWriter::FbxWriter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 67 · prototype

```
FbxWriter::FbxWriter(FbxManager & pManager,int pID,FbxStatus & pStatus)
```

Комментарий исходника

```
Constructor.
\param pManager        The FbxManager Object.
\param pID             Id for current writer.
\param pStatus         The FbxStatus object to hold error codes.
```

<a id="sym-1814789"></a>

## FbxWriter::~FbxWriter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 70 · prototype

```
FbxWriter::~FbxWriter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1814790"></a>

## FbxWriter::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 97 · prototype

```
bool FbxWriter::FileCreate(char * pFileName)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814791"></a>

## FbxWriter::FileCreate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 103 · prototype

```
bool FbxWriter::FileCreate(FbxStream * pStream,void * pStreamData)
```

Комментарий исходника

```
Creates a new file via a stream.
\param pStream The stream to write to.
\param pStreamData the user-defined stream data to be written.
```

<a id="sym-1814792"></a>

## FbxWriter::FileClose

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 107 · prototype

```
bool FbxWriter::FileClose()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814793"></a>

## FbxWriter::IsFileOpen

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 111 · prototype

```
bool FbxWriter::IsFileOpen()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814794"></a>

## FbxWriter::GetWriteOptions

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 115 · prototype

```
void FbxWriter::GetWriteOptions()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814795"></a>

## FbxWriter::Write

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 120 · prototype

```
bool FbxWriter::Write(FbxDocument * pDocument)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814796"></a>

## FbxWriter::PreprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 125 · prototype

```
bool FbxWriter::PreprocessScene(FbxScene & pScene)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814797"></a>

## FbxWriter::PostprocessScene

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 130 · prototype

```
bool FbxWriter::PostprocessScene(FbxScene & pScene)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814798"></a>

## FbxWriter::PluginWriteParameters

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 141 · prototype

```
void FbxWriter::PluginWriteParameters(FbxObject & pParams)
```

Комментарий исходника

```
Writes extension plug-ins name, version and parameters, so that we can remember if a plug-in was used during export.
This is especially useful for extension plug-ins that modify the scene and also to warn users during import if an
extension plug-in was used that could be missing.
\param pParams The parameters of the extension plug-in. The properties of the objects are used
as the parameters of the extension plug-in.
\remark This function has no implementation in this class. Only sub-class should implement it as needed. For example,
FBX 6 and FBX 7 does implement it.
```

<a id="sym-1814799"></a>

## FbxWriter::FindRootNode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 148 · prototype

```
FbxNode * FbxWriter::FindRootNode(FbxScene & pScene)
```

Комментарий исходника

```
Finds the selected root node in the specified scene.
\param pScene	The scene in which the selected root node is found.
\return			The located root node.\c NULL if the selected root node cannot be found.
```

<a id="sym-1814800"></a>

## FbxWriter::CheckSpaceInNodeNameRecursive

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 157 · prototype

```
bool FbxWriter::CheckSpaceInNodeNameRecursive(FbxNode * pNode,FbxString & pNodeNameList)
```

Комментарий исходника

```
Checks if there are spaces in the names of specified node (and its children nodes),
and writes the returned node's name in the specified string list.
\param pNode	Specifies the node to check.
\param pNodeNameList Specifies the string list where the node name that has spaces in it is recorded.
\return \c true If there are no spaces in the name of specified node (and its children nodes), 
\c false  If spaces are found.
```

<a id="sym-1814801"></a>

## FbxWriter::SetFileExportVersion

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 162 · prototype

```
bool FbxWriter::SetFileExportVersion(FbxString pVersion)
```

Комментарий исходника

```
Sets the file export version as specified.
\param pVersion The specified file export version.
```

<a id="sym-1814802"></a>

## FbxWriter::SetRenamingMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 167 · function

```
void FbxWriter::SetRenamingMode(FbxSceneRenamer::ERenamingMode pRenamingMode)
```

Выполняет присваивание mRenamingMode из pRenamingMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в mRenamingMode значение pRenamingMode
```

<a id="sym-1814803"></a>

## FbxWriter::SetResamplingRate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 172 · function

```
void FbxWriter::SetResamplingRate(double pResamplingRate)
```

Выполняет присваивание mResamplingRate из pResamplingRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в mResamplingRate значение pResamplingRate
```

<a id="sym-1814804"></a>

## FbxWriter::IsGenuine

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 178 · prototype

```
bool FbxWriter::IsGenuine()
```

Комментарий исходника

```
Test if file format is an internal plug-in .
A non genuine plug-in is a plug-in made by someone external to Autodesk FBX SDK group.
\return \c true If the file format is an internal plug-in ,\c false Otherwise .
```

<a id="sym-1814805"></a>

## FbxWriter::GetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 184 · prototype

```
FbxIOSettings * FbxWriter::GetIOSettings()
```

Комментарий исходника

```
Access to a IOSettings object.
\return The pointer to IOSettings or \c NULL \c if the object
has not been allocated.
```

<a id="sym-1814806"></a>

## FbxWriter::SetIOSettings

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 189 · prototype

```
void FbxWriter::SetIOSettings(FbxIOSettings * pIOSettings)
```

Комментарий исходника

```
Set the IOSettings pointer to be used for this writer instance.
\param pIOSettings
```

<a id="sym-1814807"></a>

## FbxWriter::SetProgressHandler

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 194 · function

```
void FbxWriter::SetProgressHandler(FbxProgress *)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1814808"></a>

## FbxWriter::SetEmbeddedFileCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 196 · function

```
void FbxWriter::SetEmbeddedFileCallback(FbxEmbeddedFileCallback *)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1814809"></a>

## FbxWriter::SupportsStreams

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 199 · prototype

```
bool FbxWriter::SupportsStreams() const
```

Комментарий исходника

```
Returns true if this writer supports FbxStream I/O. Default value is false.
```

<a id="sym-1814810"></a>

## FbxWriter::PluginsWriteBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 204 · prototype

```
void FbxWriter::PluginsWriteBegin(FbxScene & pScene)
```

Комментарий исходника

```
! Function called by FBX before writing out the scene (FbxScene).
```

<a id="sym-1814811"></a>

## FbxWriter::PluginsWrite

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 210 · prototype

```
void FbxWriter::PluginsWrite(FbxIO & pFbx,bool pWriteObjectId)
```

Комментарий исходника

```
Function called by FBX before writing out any FBX object.
\param pFbx              File object.
\param pWriteObjectId    Flag to write out object id.
```

<a id="sym-1814812"></a>

## FbxWriter::PluginsWriteEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 212 · prototype

```
void FbxWriter::PluginsWriteEnd(FbxScene & pScene)
```

Комментарий исходника

```
! Function called by FBX after writing out the scene (FbxScene).
```

<a id="sym-1814813"></a>

## FbxWriter::GetStatus

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 220 · function

```
FbxStatus & FbxWriter::GetStatus()
```

Границы Ctags · строки 220–220

```
220 Возвращает mStatus
```

<a id="sym-1814814"></a>

## FbxWriter::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/fileio/fbxwriter.h, строка 224 · function

```
FbxWriter & FbxWriter::operator =(FbxWriter const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 224–224

```
224 Возвращает *this
```

<a id="sym-1814815"></a>

## FbxAnimCurveTangentInfo::FbxAnimCurveTangentInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 109 · function

```
FbxAnimCurveTangentInfo::FbxAnimCurveTangentInfo()
```

AST · строки 109–117

```
111 Записывает в mDerivative значение 0
112 Записывает в mWeight значение FbxAnimCurveDef::sDEFAULT_WEIGHT
113 Записывает в mWeighted значение false
114 Записывает в mVelocity значение FbxAnimCurveDef::sDEFAULT_VELOCITY
115 Записывает в mHasVelocity значение false
116 Записывает в mAuto значение 0
```

<a id="sym-1814816"></a>

## FbxAnimCurveKey_Impl::~FbxAnimCurveKey_Impl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 139 · function

```
FbxAnimCurveKey_Impl::~FbxAnimCurveKey_Impl()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1814817"></a>

## FbxAnimCurveKey_Impl::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 143 · prototype

```
FbxAnimCurveKey_Impl & FbxAnimCurveKey_Impl::operator =(const FbxAnimCurveKey_Impl & pFKey)
```

Явное объявление · строки 143–143

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1814818"></a>

## FbxAnimCurveKey_Impl::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 149 · prototype

```
void FbxAnimCurveKey_Impl::Set(FbxTime pTime,float pValue)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814819"></a>

## FbxAnimCurveKey_Impl::SetTCB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 162 · prototype

```
void FbxAnimCurveKey_Impl::SetTCB(FbxTime pTime,float pValue,float pData0=0.0f,float pData1=0.0f,float pData2=0.0f)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814820"></a>

## FbxAnimCurveKey_Impl::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 167 · prototype

```
float FbxAnimCurveKey_Impl::GetValue() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814821"></a>

## FbxAnimCurveKey_Impl::SetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 172 · prototype

```
void FbxAnimCurveKey_Impl::SetValue(float pValue)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814822"></a>

## FbxAnimCurveKey_Impl::GetInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 177 · prototype

```
FbxAnimCurveDef::EInterpolationType FbxAnimCurveKey_Impl::GetInterpolation() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814823"></a>

## FbxAnimCurveKey_Impl::SetInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 182 · prototype

```
void FbxAnimCurveKey_Impl::SetInterpolation(FbxAnimCurveDef::EInterpolationType pInterpolation)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814824"></a>

## FbxAnimCurveKey_Impl::GetTangentMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 190 · prototype

```
FbxAnimCurveDef::ETangentMode FbxAnimCurveKey_Impl::GetTangentMode(bool pIncludeOverrides=false) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814825"></a>

## FbxAnimCurveKey_Impl::SetTangentMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 195 · prototype

```
void FbxAnimCurveKey_Impl::SetTangentMode(FbxAnimCurveDef::ETangentMode pTangentMode)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814826"></a>

## FbxAnimCurveKey_Impl::GetTangentWeightMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 201 · prototype

```
FbxAnimCurveDef::EWeightedMode FbxAnimCurveKey_Impl::GetTangentWeightMode() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814827"></a>

## FbxAnimCurveKey_Impl::SetTangentWeightMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 236 · prototype

```
void FbxAnimCurveKey_Impl::SetTangentWeightMode(FbxAnimCurveDef::EWeightedMode pTangentWeightMode,FbxAnimCurveDef::EWeightedMode pMask=FbxAnimCurveDef::eWeightedAll)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814828"></a>

## FbxAnimCurveKey_Impl::SetTangentWeightAndAdjustTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 248 · prototype

```
void FbxAnimCurveKey_Impl::SetTangentWeightAndAdjustTangent(FbxAnimCurveDef::EDataIndex pIndex,double pWeight)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814829"></a>

## FbxAnimCurveKey_Impl::GetTangentVelocityMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 254 · prototype

```
FbxAnimCurveDef::EVelocityMode FbxAnimCurveKey_Impl::GetTangentVelocityMode() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814830"></a>

## FbxAnimCurveKey_Impl::SetTangentVelocityMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 265 · prototype

```
void FbxAnimCurveKey_Impl::SetTangentVelocityMode(FbxAnimCurveDef::EVelocityMode pTangentVelocityMode,FbxAnimCurveDef::EVelocityMode pMask=FbxAnimCurveDef::eVelocityAll)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814831"></a>

## FbxAnimCurveKey_Impl::GetConstantMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 272 · prototype

```
FbxAnimCurveDef::EConstantMode FbxAnimCurveKey_Impl::GetConstantMode() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814832"></a>

## FbxAnimCurveKey_Impl::SetConstantMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 278 · prototype

```
void FbxAnimCurveKey_Impl::SetConstantMode(FbxAnimCurveDef::EConstantMode pMode)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814833"></a>

## FbxAnimCurveKey_Impl::GetDataFloat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 294 · prototype

```
float FbxAnimCurveKey_Impl::GetDataFloat(FbxAnimCurveDef::EDataIndex pIndex) const
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814834"></a>

## FbxAnimCurveKey_Impl::SetDataFloat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 307 · prototype

```
void FbxAnimCurveKey_Impl::SetDataFloat(FbxAnimCurveDef::EDataIndex pIndex,float pValue)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814835"></a>

## FbxAnimCurveKey_Impl::SetTangentVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 313 · prototype

```
void FbxAnimCurveKey_Impl::SetTangentVisibility(FbxAnimCurveDef::ETangentVisibility pVisibility)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814836"></a>

## FbxAnimCurveKey_Impl::GetTangentVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 319 · prototype

```
FbxAnimCurveDef::ETangentVisibility FbxAnimCurveKey_Impl::GetTangentVisibility() const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814837"></a>

## FbxAnimCurveKey_Impl::SetBreak

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 327 · prototype

```
void FbxAnimCurveKey_Impl::SetBreak(bool pVal)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814838"></a>

## FbxAnimCurveKey_Impl::GetBreak

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 335 · prototype

```
bool FbxAnimCurveKey_Impl::GetBreak() const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814839"></a>

## FbxAnimCurveKey::FbxAnimCurveKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 353 · function

```
FbxAnimCurveKey::FbxAnimCurveKey()
```

AST · строки 353–357

```
353 Инициализирует — : FbxAnimCurveKeyBase()
355 Вызывает FBX_ASSERT(mAllocatorFct != NULL)
356 Записывает в mImpl значение (*mAllocatorFct)()
```

<a id="sym-1814840"></a>

## FbxAnimCurveKey::FbxAnimCurveKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 362 · function

```
FbxAnimCurveKey::FbxAnimCurveKey(FbxTime pTime)
```

AST · строки 362–367

```
362 Инициализирует — : FbxAnimCurveKeyBase()
364 Вызывает FBX_ASSERT(mAllocatorFct != NULL)
365 Записывает в mImpl значение (*mAllocatorFct)()
366 Вызывает SetTime(pTime)
```

<a id="sym-1814841"></a>

## FbxAnimCurveKey::FbxAnimCurveKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 373 · function

```
FbxAnimCurveKey::FbxAnimCurveKey(FbxTime pTime,float pVal)
```

AST · строки 373–378

```
373 Инициализирует — : FbxAnimCurveKeyBase()
375 Вызывает FBX_ASSERT(mAllocatorFct != NULL)
376 Записывает в mImpl значение (*mAllocatorFct)()
377 Вызывает Set(pTime, pVal)
```

<a id="sym-1814842"></a>

## FbxAnimCurveKey::FbxAnimCurveKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 382 · function

```
FbxAnimCurveKey::FbxAnimCurveKey(FbxAnimCurveKey const & pFKey)
```

AST · строки 382–387

```
382 Инициализирует — : FbxAnimCurveKeyBase()
384 Вызывает FBX_ASSERT(mCopyAllocatorFct != NULL)
385 Вызывает SetTime(pFKey.GetTime())
386 Записывает в mImpl значение mCopyAllocatorFct(pFKey.GetImpl())
```

<a id="sym-1814843"></a>

## FbxAnimCurveKey::~FbxAnimCurveKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 391 · function

```
FbxAnimCurveKey::~FbxAnimCurveKey()
```

AST · строки 391–395

```
393 Вызывает FBX_ASSERT(mDeallocatorFct != NULL)
394 Вызывает (*mDeallocatorFct)(mImpl)
```

<a id="sym-1814844"></a>

## FbxAnimCurveKey::operator =

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 399 · function

```
FbxAnimCurveKey & FbxAnimCurveKey::operator =(const FbxAnimCurveKey & pFKey)
```

Границы Ctags · строки 399–408

```
401 Вызывает FBX_ASSERT(mImpl)
402 Если (mImpl)
404   Записывает в *mImpl значение *(pFKey.GetImpl())
406 Вызывает SetTime(pFKey.GetTime())
407 Возвращает *this
```

<a id="sym-1814845"></a>

## FbxAnimCurveKey::GetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 413 · function

```
FbxTime FbxAnimCurveKey::GetTime() const
```

Возвращает результат FbxAnimCurveKeyBase::GetTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает FbxAnimCurveKeyBase::GetTime()
```

<a id="sym-1814846"></a>

## FbxAnimCurveKey::SetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 421 · function

```
void FbxAnimCurveKey::SetTime(const FbxTime & pTime)
```

Передаёт управление FbxAnimCurveKeyBase::SetTime с аргументами pTime. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает FbxAnimCurveKeyBase::SetTime(pTime)
```

<a id="sym-1814847"></a>

## FbxAnimCurveKey::Set

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 430 · function

```
void FbxAnimCurveKey::Set(FbxTime pTime,float pValue)
```

AST · строки 430–434

```
432 Вызывает FbxAnimCurveKeyBase::SetTime(pTime)
433 Вызывает mImpl->Set(pTime, pValue)
```

<a id="sym-1814848"></a>

## FbxAnimCurveKey::SetTCB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 447 · function

```
void FbxAnimCurveKey::SetTCB(FbxTime pTime,float pValue,float pData0=0.0f,float pData1=0.0f,float pData2=0.0f)
```

AST · строки 447–451

```
449 Вызывает FbxAnimCurveKeyBase::SetTime(pTime)
450 Вызывает mImpl->SetTCB(pTime, pValue, pData0, pData1, pData2)
```

<a id="sym-1814849"></a>

## FbxAnimCurveKey::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 456 · function

```
float FbxAnimCurveKey::GetValue() const
```

Возвращает результат mImpl->GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает mImpl->GetValue()
```

<a id="sym-1814850"></a>

## FbxAnimCurveKey::SetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 464 · function

```
void FbxAnimCurveKey::SetValue(float pValue)
```

Передаёт управление mImpl->SetValue с аргументами pValue. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает mImpl->SetValue(pValue)
```

<a id="sym-1814851"></a>

## FbxAnimCurveKey::GetInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 473 · function

```
FbxAnimCurveDef::EInterpolationType FbxAnimCurveKey::GetInterpolation()
```

Возвращает результат mImpl->GetInterpolation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает mImpl->GetInterpolation()
```

<a id="sym-1814852"></a>

## FbxAnimCurveKey::SetInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 481 · function

```
void FbxAnimCurveKey::SetInterpolation(FbxAnimCurveDef::EInterpolationType pInterpolation)
```

Передаёт управление mImpl->SetInterpolation с аргументами pInterpolation. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает mImpl->SetInterpolation(pInterpolation)
```

<a id="sym-1814853"></a>

## FbxAnimCurveKey::GetTangentMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 492 · function

```
FbxAnimCurveDef::ETangentMode FbxAnimCurveKey::GetTangentMode(bool pIncludeOverrides=false)
```

Возвращает результат mImpl->GetTangentMode с аргументами pIncludeOverrides. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает mImpl->GetTangentMode(pIncludeOverrides)
```

<a id="sym-1814854"></a>

## FbxAnimCurveKey::SetTangentMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 500 · function

```
void FbxAnimCurveKey::SetTangentMode(FbxAnimCurveDef::ETangentMode pTangentMode)
```

Передаёт управление mImpl->SetTangentMode с аргументами pTangentMode. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает mImpl->SetTangentMode(pTangentMode)
```

<a id="sym-1814855"></a>

## FbxAnimCurveKey::GetTangentWeightMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 509 · function

```
FbxAnimCurveDef::EWeightedMode FbxAnimCurveKey::GetTangentWeightMode() const
```

Возвращает результат mImpl->GetTangentWeightMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает mImpl->GetTangentWeightMode()
```

<a id="sym-1814856"></a>

## FbxAnimCurveKey::SetTangentWeightMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 547 · function

```
void FbxAnimCurveKey::SetTangentWeightMode(FbxAnimCurveDef::EWeightedMode pTangentWeightMode,FbxAnimCurveDef::EWeightedMode pMask=FbxAnimCurveDef::eWeightedAll)
```

Передаёт управление mImpl->SetTangentWeightMode с аргументами pTangentWeightMode, pMask. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает mImpl->SetTangentWeightMode(pTangentWeightMode, pMask)
```

<a id="sym-1814857"></a>

## FbxAnimCurveKey::SetTangentWeightAndAdjustTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 562 · function

```
void FbxAnimCurveKey::SetTangentWeightAndAdjustTangent(FbxAnimCurveDef::EDataIndex pIndex,double pWeight)
```

Передаёт управление mImpl->SetTangentWeightAndAdjustTangent с аргументами pIndex, pWeight. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает mImpl->SetTangentWeightAndAdjustTangent(pIndex, pWeight)
```

<a id="sym-1814858"></a>

## FbxAnimCurveKey::GetTangentVelocityMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 571 · function

```
FbxAnimCurveDef::EVelocityMode FbxAnimCurveKey::GetTangentVelocityMode() const
```

Возвращает результат mImpl->GetTangentVelocityMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает mImpl->GetTangentVelocityMode()
```

<a id="sym-1814859"></a>

## FbxAnimCurveKey::SetTangentVelocityMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 585 · function

```
void FbxAnimCurveKey::SetTangentVelocityMode(FbxAnimCurveDef::EVelocityMode pTangentVelocityMode,FbxAnimCurveDef::EVelocityMode pMask=FbxAnimCurveDef::eVelocityAll)
```

Передаёт управление mImpl->SetTangentVelocityMode с аргументами pTangentVelocityMode, pMask. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает mImpl->SetTangentVelocityMode(pTangentVelocityMode, pMask)
```

<a id="sym-1814860"></a>

## FbxAnimCurveKey::GetConstantMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 595 · function

```
FbxAnimCurveDef::EConstantMode FbxAnimCurveKey::GetConstantMode() const
```

Возвращает результат mImpl->GetConstantMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает mImpl->GetConstantMode()
```

<a id="sym-1814861"></a>

## FbxAnimCurveKey::SetConstantMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 604 · function

```
void FbxAnimCurveKey::SetConstantMode(FbxAnimCurveDef::EConstantMode pMode)
```

Передаёт управление mImpl->SetConstantMode с аргументами pMode. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает mImpl->SetConstantMode(pMode)
```

<a id="sym-1814862"></a>

## FbxAnimCurveKey::GetDataFloat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 623 · function

```
float FbxAnimCurveKey::GetDataFloat(FbxAnimCurveDef::EDataIndex pIndex) const
```

Возвращает результат mImpl->GetDataFloat с аргументами pIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает mImpl->GetDataFloat(pIndex)
```

<a id="sym-1814863"></a>

## FbxAnimCurveKey::SetDataFloat

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 639 · function

```
void FbxAnimCurveKey::SetDataFloat(FbxAnimCurveDef::EDataIndex pIndex,float pValue)
```

Передаёт управление mImpl->SetDataFloat с аргументами pIndex, pValue. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает mImpl->SetDataFloat(pIndex, pValue)
```

<a id="sym-1814864"></a>

## FbxAnimCurveKey::SetTangentVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 648 · function

```
void FbxAnimCurveKey::SetTangentVisibility(FbxAnimCurveDef::ETangentVisibility pVisibility)
```

Передаёт управление mImpl->SetTangentVisibility с аргументами pVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 648–651

```
650 Вызывает mImpl->SetTangentVisibility(pVisibility)
```

<a id="sym-1814865"></a>

## FbxAnimCurveKey::GetTangentVisibility

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 657 · function

```
FbxAnimCurveDef::ETangentVisibility FbxAnimCurveKey::GetTangentVisibility() const
```

Возвращает результат mImpl->GetTangentVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–660

```
659 Возвращает mImpl->GetTangentVisibility()
```

<a id="sym-1814866"></a>

## FbxAnimCurveKey::SetBreak

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 668 · function

```
void FbxAnimCurveKey::SetBreak(bool pVal)
```

Передаёт управление mImpl->SetBreak с аргументами pVal. Сам вызов записан как отдельная инструкция.

AST · строки 668–671

```
670 Вызывает mImpl->SetBreak(pVal)
```

<a id="sym-1814867"></a>

## FbxAnimCurveKey::GetBreak

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 679 · function

```
bool FbxAnimCurveKey::GetBreak() const
```

Возвращает результат mImpl->GetBreak без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает mImpl->GetBreak()
```

<a id="sym-1814868"></a>

## FbxAnimCurveKey::GetImpl

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 687 · function

```
FbxAnimCurveKey_Impl * FbxAnimCurveKey::GetImpl() const
```

AST · строки 687–690

```
689 Возвращает mImpl
```

<a id="sym-1814869"></a>

## FbxAnimCurveKey::SetAllocatorFct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 695 · prototype

```
void FbxAnimCurveKey::SetAllocatorFct(FbxAnimCurveKey_Impl * (* pAllocatorFct)())
```

Комментарий исходника

```
Set allocator function
\param pAllocatorFct Allocator function
```

<a id="sym-1814870"></a>

## FbxAnimCurveKey::SetCopyAllocatorFct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 700 · prototype

```
void FbxAnimCurveKey::SetCopyAllocatorFct(FbxAnimCurveKey_Impl * (* pCopyAllocatorFct)(FbxAnimCurveKey_Impl *))
```

Комментарий исходника

```
Set copy allocator function
\param pCopyAllocatorFct Copy allocator function
```

<a id="sym-1814871"></a>

## FbxAnimCurveKey::SetDeallocatorFct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 705 · prototype

```
void FbxAnimCurveKey::SetDeallocatorFct(void (* pDeallocatorFct)(FbxAnimCurveKey_Impl *))
```

Комментарий исходника

```
Set deallocator function
\param pDeallocatorFct Deallocator function
```

<a id="sym-1814872"></a>

## FbxAnimCurve::FBXSDK_ABSTRACT_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 781 · prototype

```
FbxAnimCurve::FBXSDK_ABSTRACT_OBJECT_DECLARE(FbxAnimCurve,FbxAnimCurveBase)
```

[Одноимённые определения макроса](macros.md#macro-536)

<a id="sym-1814873"></a>

## FbxAnimCurve::Create

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 794 · prototype

```
FbxAnimCurve * FbxAnimCurve::Create(FbxScene * pContainer,const char * pName)
```

Комментарий исходника

```
Create a FbxAnimCurve.
\param pContainer Scene to which the created animation curve belongs.
\param pName Name of the animation curve.
\return Newly created animation curve
```

<a id="sym-1814874"></a>

## FbxAnimCurve::ResizeKeyBuffer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 805 · prototype

```
void FbxAnimCurve::ResizeKeyBuffer(int pKeyCount)
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814875"></a>

## FbxAnimCurve::KeyModifyBegin

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 810 · prototype

```
void FbxAnimCurve::KeyModifyBegin()
```

Явное объявление · строки 810–810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814876"></a>

## FbxAnimCurve::KeyModifyEnd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 815 · prototype

```
void FbxAnimCurve::KeyModifyEnd()
```

Явное объявление · строки 815–815

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814877"></a>

## FbxAnimCurve::KeyClear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 818 · prototype

```
void FbxAnimCurve::KeyClear()
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814878"></a>

## FbxAnimCurve::KeyGetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 823 · prototype

```
int FbxAnimCurve::KeyGetCount() const
```

Явное объявление · строки 823–823

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814879"></a>

## FbxAnimCurve::KeyAdd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 842 · prototype

```
int FbxAnimCurve::KeyAdd(FbxTime pTime,FbxAnimCurveKeyBase & pKey,int * pLast=NULL)
```

Явное объявление · строки 842–842

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814880"></a>

## FbxAnimCurve::KeyAdd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 858 · prototype

```
int FbxAnimCurve::KeyAdd(FbxTime pTime,int * pLast=NULL)
```

Явное объявление · строки 858–858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814881"></a>

## FbxAnimCurve::KeySet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 868 · prototype

```
bool FbxAnimCurve::KeySet(int pIndex,FbxAnimCurveKeyBase & pKey)
```

Явное объявление · строки 868–868

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814882"></a>

## FbxAnimCurve::KeyRemove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 874 · prototype

```
bool FbxAnimCurve::KeyRemove(int pIndex)
```

Явное объявление · строки 874–874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814883"></a>

## FbxAnimCurve::KeyRemove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 881 · prototype

```
bool FbxAnimCurve::KeyRemove(int pStartIndex,int pEndIndex)
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814884"></a>

## FbxAnimCurve::KeyInsert

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 898 · prototype

```
int FbxAnimCurve::KeyInsert(FbxTime pTime,int * pLast=NULL)
```

Явное объявление · строки 898–898

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814885"></a>

## FbxAnimCurve::KeyFind

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 913 · prototype

```
double FbxAnimCurve::KeyFind(FbxTime pTime,int * pLast=NULL)
```

Явное объявление · строки 913–913

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814886"></a>

## FbxAnimCurve::KeyScaleValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 919 · prototype

```
bool FbxAnimCurve::KeyScaleValue(float pMultValue)
```

Явное объявление · строки 919–919

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814887"></a>

## FbxAnimCurve::KeyScaleValueAndTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 925 · prototype

```
bool FbxAnimCurve::KeyScaleValueAndTangent(float pMultValue)
```

Явное объявление · строки 925–925

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814888"></a>

## FbxAnimCurve::KeySet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 950 · prototype

```
void FbxAnimCurve::KeySet(int pKeyIndex,FbxTime pTime,float pValue,FbxAnimCurveDef::EInterpolationType pInterpolation=FbxAnimCurveDef::eInterpolationCubic,FbxAnimCurveDef::ETangentMode pTangentMode=FbxAnimCurveDef::eTangentAuto,float pData0=0.0,float pData1=0.0,FbxAnimCurveDef::EWeightedMode pTangentWeightMode=FbxAnimCurveDef::eWeightedNone,float pWeight0=FbxAnimCurveDef::sDEFAULT_WEIGHT,float pWeight1=FbxAnimCurveDef::sDEFAULT_WEIGHT,float pVelocity0=FbxAnimCurveDef::sDEFAULT_VELOCITY,float pVelocity1=FbxAnimCurveDef::sDEFAULT_VELOCITY)
```

Явное объявление · строки 950–950

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814889"></a>

## FbxAnimCurve::KeySetTCB

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 964 · prototype

```
void FbxAnimCurve::KeySetTCB(int pKeyIndex,FbxTime pTime,float pValue,float pData0=0.0f,float pData1=0.0f,float pData2=0.0f)
```

Явное объявление · строки 964–964

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814890"></a>

## FbxAnimCurve::KeyGetInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 970 · prototype

```
FbxAnimCurveDef::EInterpolationType FbxAnimCurve::KeyGetInterpolation(int pKeyIndex) const
```

Явное объявление · строки 970–970

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814891"></a>

## FbxAnimCurve::KeySetInterpolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 976 · prototype

```
void FbxAnimCurve::KeySetInterpolation(int pKeyIndex,FbxAnimCurveDef::EInterpolationType pInterpolation)
```

Явное объявление · строки 976–976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814892"></a>

## FbxAnimCurve::KeyGetConstantMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 984 · prototype

```
FbxAnimCurveDef::EConstantMode FbxAnimCurve::KeyGetConstantMode(int pKeyIndex) const
```

Явное объявление · строки 984–984

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814893"></a>

## FbxAnimCurve::KeyGetTangentMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 993 · prototype

```
FbxAnimCurveDef::ETangentMode FbxAnimCurve::KeyGetTangentMode(int pKeyIndex,bool pIncludeOverrides=false) const
```

Явное объявление · строки 993–993

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814894"></a>

## FbxAnimCurve::KeySetConstantMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1000 · prototype

```
void FbxAnimCurve::KeySetConstantMode(int pKeyIndex,FbxAnimCurveDef::EConstantMode pMode)
```

Явное объявление · строки 1000–1000

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814895"></a>

## FbxAnimCurve::KeySetTangentMode

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1007 · prototype

```
void FbxAnimCurve::KeySetTangentMode(int pKeyIndex,FbxAnimCurveDef::ETangentMode pTangent)
```

Явное объявление · строки 1007–1007

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814896"></a>

## FbxAnimCurve::KeyGet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1015 · prototype

```
FbxAnimCurveKey FbxAnimCurve::KeyGet(int pIndex) const
```

Явное объявление · строки 1015–1015

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814897"></a>

## FbxAnimCurve::KeyGetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1021 · prototype

```
float FbxAnimCurve::KeyGetValue(int pKeyIndex) const
```

Явное объявление · строки 1021–1021

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814898"></a>

## FbxAnimCurve::KeySetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1027 · prototype

```
void FbxAnimCurve::KeySetValue(int pKeyIndex,float pValue)
```

Явное объявление · строки 1027–1027

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814899"></a>

## FbxAnimCurve::KeyIncValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1033 · prototype

```
void FbxAnimCurve::KeyIncValue(int pKeyIndex,float pValue)
```

Явное объявление · строки 1033–1033

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814900"></a>

## FbxAnimCurve::KeyMultValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1040 · prototype

```
void FbxAnimCurve::KeyMultValue(int pKeyIndex,float pValue)
```

Явное объявление · строки 1040–1040

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814901"></a>

## FbxAnimCurve::KeyMultTangent

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1048 · prototype

```
void FbxAnimCurve::KeyMultTangent(int pKeyIndex,float pValue)
```

Явное объявление · строки 1048–1048

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814902"></a>

## FbxAnimCurve::KeyGetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1054 · prototype

```
FbxTime FbxAnimCurve::KeyGetTime(int pKeyIndex) const
```

Явное объявление · строки 1054–1054

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814903"></a>

## FbxAnimCurve::KeySetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1061 · prototype

```
void FbxAnimCurve::KeySetTime(int pKeyIndex,FbxTime pTime)
```

Явное объявление · строки 1061–1061

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814904"></a>

## FbxAnimCurve::KeySetBreak

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1069 · prototype

```
void FbxAnimCurve::KeySetBreak(int pKeyIndex,bool pVal)
```

Явное объявление · строки 1069–1069

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814905"></a>

## FbxAnimCurve::KeyGetBreak

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1077 · prototype

```
bool FbxAnimCurve::KeyGetBreak(int pKeyIndex) const
```

Явное объявление · строки 1077–1077

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814906"></a>

## FbxAnimCurve::KeyGetLeftDerivative

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1090 · prototype

```
float FbxAnimCurve::KeyGetLeftDerivative(int pIndex)
```

Явное объявление · строки 1090–1090

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814907"></a>

## FbxAnimCurve::KeySetLeftDerivative

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1101 · prototype

```
void FbxAnimCurve::KeySetLeftDerivative(int pIndex,float pValue)
```

Явное объявление · строки 1101–1101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814908"></a>

## FbxAnimCurve::KeyGetLeftAuto

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1110 · prototype

```
float FbxAnimCurve::KeyGetLeftAuto(int pIndex,bool pApplyOvershootProtection=false)
```

Явное объявление · строки 1110–1110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814909"></a>

## FbxAnimCurve::KeyGetLeftDerivativeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1118 · prototype

```
FbxAnimCurveTangentInfo FbxAnimCurve::KeyGetLeftDerivativeInfo(int pIndex)
```

Явное объявление · строки 1118–1118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814910"></a>

## FbxAnimCurve::KeySetLeftDerivativeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1131 · prototype

```
void FbxAnimCurve::KeySetLeftDerivativeInfo(int pIndex,const FbxAnimCurveTangentInfo & pValue,bool pForceDerivative=false)
```

Явное объявление · строки 1131–1131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814911"></a>

## FbxAnimCurve::KeyGetRightDerivative

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1139 · prototype

```
float FbxAnimCurve::KeyGetRightDerivative(int pIndex)
```

Явное объявление · строки 1139–1139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814912"></a>

## FbxAnimCurve::KeySetRightDerivative

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1150 · prototype

```
void FbxAnimCurve::KeySetRightDerivative(int pIndex,float pValue)
```

Явное объявление · строки 1150–1150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814913"></a>

## FbxAnimCurve::KeyGetRightAuto

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1159 · prototype

```
float FbxAnimCurve::KeyGetRightAuto(int pIndex,bool pApplyOvershootProtection=false)
```

Явное объявление · строки 1159–1159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814914"></a>

## FbxAnimCurve::KeyGetRightDerivativeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1167 · prototype

```
FbxAnimCurveTangentInfo FbxAnimCurve::KeyGetRightDerivativeInfo(int pIndex)
```

Явное объявление · строки 1167–1167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814915"></a>

## FbxAnimCurve::KeySetRightDerivativeInfo

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1180 · prototype

```
void FbxAnimCurve::KeySetRightDerivativeInfo(int pIndex,const FbxAnimCurveTangentInfo & pValue,bool pForceDerivative=false)
```

Явное объявление · строки 1180–1180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814916"></a>

## FbxAnimCurve::KeyIsLeftTangentWeighted

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1188 · prototype

```
bool FbxAnimCurve::KeyIsLeftTangentWeighted(int pIndex) const
```

Явное объявление · строки 1188–1188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814917"></a>

## FbxAnimCurve::KeyIsRightTangentWeighted

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1196 · prototype

```
bool FbxAnimCurve::KeyIsRightTangentWeighted(int pIndex) const
```

Явное объявление · строки 1196–1196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814918"></a>

## FbxAnimCurve::KeyGetLeftTangentWeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1204 · prototype

```
float FbxAnimCurve::KeyGetLeftTangentWeight(int pIndex) const
```

Явное объявление · строки 1204–1204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814919"></a>

## FbxAnimCurve::KeyGetRightTangentWeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1212 · prototype

```
float FbxAnimCurve::KeyGetRightTangentWeight(int pIndex) const
```

Явное объявление · строки 1212–1212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814920"></a>

## FbxAnimCurve::KeySetLeftTangentWeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1225 · prototype

```
void FbxAnimCurve::KeySetLeftTangentWeight(int pIndex,float pWeight,bool pAdjustTan=false)
```

Явное объявление · строки 1225–1225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814921"></a>

## FbxAnimCurve::KeySetRightTangentWeight

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1238 · prototype

```
void FbxAnimCurve::KeySetRightTangentWeight(int pIndex,float pWeight,bool pAdjustTan=false)
```

Явное объявление · строки 1238–1238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814922"></a>

## FbxAnimCurve::KeyGetLeftTangentVelocity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1246 · prototype

```
float FbxAnimCurve::KeyGetLeftTangentVelocity(int pIndex) const
```

Явное объявление · строки 1246–1246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814923"></a>

## FbxAnimCurve::KeyGetRightTangentVelocity

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1254 · prototype

```
float FbxAnimCurve::KeyGetRightTangentVelocity(int pIndex) const
```

Явное объявление · строки 1254–1254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814924"></a>

## FbxAnimCurve::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1273 · prototype

```
float FbxAnimCurve::Evaluate(FbxTime pTime,int * pLast=NULL)
```

Явное объявление · строки 1273–1273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814925"></a>

## FbxAnimCurve::EvaluateIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1286 · prototype

```
float FbxAnimCurve::EvaluateIndex(double pIndex)
```

Явное объявление · строки 1286–1286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814926"></a>

## FbxAnimCurve::EvaluateLeftDerivative

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1297 · prototype

```
float FbxAnimCurve::EvaluateLeftDerivative(FbxTime pTime,int * pLast=NULL)
```

Явное объявление · строки 1297–1297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814927"></a>

## FbxAnimCurve::EvaluateRightDerivative

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1308 · prototype

```
float FbxAnimCurve::EvaluateRightDerivative(FbxTime pTime,int * pLast=NULL)
```

Явное объявление · строки 1308–1308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814928"></a>

## FbxAnimCurve::GetTimeInterval

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1321 · prototype

```
bool FbxAnimCurve::GetTimeInterval(FbxTimeSpan & pTimeInterval)
```

Явное объявление · строки 1321–1321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814929"></a>

## FbxAnimCurve::CopyFrom

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1329 · prototype

```
void FbxAnimCurve::CopyFrom(FbxAnimCurve & pSource,bool pWithKeys=true)
```

Явное объявление · строки 1329–1329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814930"></a>

## FbxAnimCurve::GetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1336 · prototype

```
float FbxAnimCurve::GetValue(int pCurveNodeIndex=0)
```

Явное объявление · строки 1336–1336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814931"></a>

## FbxAnimCurve::SetValue

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1343 · prototype

```
void FbxAnimCurve::SetValue(float pValue,int pCurveNodeIndex=0)
```

Явное объявление · строки 1343–1343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814932"></a>

## FbxAnimCurve::GetKFCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1350 · prototype

```
KFCurve * FbxAnimCurve::GetKFCurve()
```

Явное объявление · строки 1350–1350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814933"></a>

## FbxAnimCurve::Store

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1351 · prototype

```
bool FbxAnimCurve::Store(FbxIO * pFileObject,bool pLegacyVersion=false)
```

Явное объявление · строки 1351–1351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814934"></a>

## FbxAnimCurve::Retrieve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1352 · prototype

```
bool FbxAnimCurve::Retrieve(FbxIO * pFileObject)
```

Явное объявление · строки 1352–1352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814935"></a>

## FbxAnimCurve::ExtrapolationSyncCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurve.h, строка 1353 · prototype

```
void FbxAnimCurve::ExtrapolationSyncCallback()
```

Явное объявление · строки 1353–1353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814936"></a>

## FbxAnimCurveKeyBase::FbxAnimCurveKeyBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 38 · function

```
FbxAnimCurveKeyBase::FbxAnimCurveKeyBase()
```

Выполняет присваивание mTime из FBXSDK_TIME_ZERO. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в mTime значение FBXSDK_TIME_ZERO
```

<a id="sym-1814937"></a>

## FbxAnimCurveKeyBase::~FbxAnimCurveKeyBase

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 45 · function

```
FbxAnimCurveKeyBase::~FbxAnimCurveKeyBase()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1814938"></a>

## FbxAnimCurveKeyBase::GetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 50 · function

```
FbxTime FbxAnimCurveKeyBase::GetTime() const
```

AST · строки 50–53

```
52 Возвращает mTime
```

<a id="sym-1814939"></a>

## FbxAnimCurveKeyBase::SetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 58 · function

```
void FbxAnimCurveKeyBase::SetTime(const FbxTime & pTime)
```

Выполняет присваивание mTime из pTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–60

```
59 Записывает в mTime значение pTime
```

<a id="sym-1814940"></a>

## FbxAnimCurveBase::FBXSDK_ABSTRACT_OBJECT_DECLARE

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 72 · prototype

```
FbxAnimCurveBase::FBXSDK_ABSTRACT_OBJECT_DECLARE(FbxAnimCurveBase,FbxObject)
```

[Одноимённые определения макроса](macros.md#macro-536)

<a id="sym-1814941"></a>

## FbxAnimCurveBase::KeyClear

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 81 · prototype

```
void FbxAnimCurveBase::KeyClear()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814942"></a>

## FbxAnimCurveBase::KeyGetCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 84 · prototype

```
int FbxAnimCurveBase::KeyGetCount() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814943"></a>

## FbxAnimCurveBase::KeyAdd

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 95 · prototype

```
int FbxAnimCurveBase::KeyAdd(FbxTime pTime,FbxAnimCurveKeyBase & pKey,int * pLast=NULL)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814944"></a>

## FbxAnimCurveBase::KeySet

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 105 · prototype

```
bool FbxAnimCurveBase::KeySet(int pIndex,FbxAnimCurveKeyBase & pKey)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814945"></a>

## FbxAnimCurveBase::KeyRemove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 111 · prototype

```
bool FbxAnimCurveBase::KeyRemove(int pIndex)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814946"></a>

## FbxAnimCurveBase::KeyRemove

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 118 · prototype

```
bool FbxAnimCurveBase::KeyRemove(int pStartIndex,int pEndIndex)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814947"></a>

## FbxAnimCurveBase::KeyGetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 130 · function

```
FbxTime FbxAnimCurveBase::KeyGetTime(int) const
```

AST · строки 130–130

```
130 Возвращает FBXSDK_TIME_INFINITE
```

<a id="sym-1814948"></a>

## FbxAnimCurveBase::KeySetTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 136 · prototype

```
void FbxAnimCurveBase::KeySetTime(int pKeyIndex,FbxTime pTime)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814949"></a>

## FbxAnimCurveBase::SetPreExtrapolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 164 · prototype

```
void FbxAnimCurveBase::SetPreExtrapolation(EExtrapolationType pExtrapolation)
```

Комментарий исходника

```
Set pre-extrapolation mode.
\param pExtrapolation The pre-extrapolation mode to set.
```

<a id="sym-1814950"></a>

## FbxAnimCurveBase::GetPreExtrapolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 169 · function

```
EExtrapolationType FbxAnimCurveBase::GetPreExtrapolation() const
```

AST · строки 169–169

```
169 Возвращает mPreExtrapolation
```

<a id="sym-1814951"></a>

## FbxAnimCurveBase::SetPreExtrapolationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 175 · prototype

```
void FbxAnimCurveBase::SetPreExtrapolationCount(unsigned long pCount)
```

Комментарий исходника

```
Set pre-extrapolation count.
\param pCount Number of repetitions if pre-extrapolation mode is
      REPETITION or MIRROR_REPETITION.
```

<a id="sym-1814952"></a>

## FbxAnimCurveBase::GetPreExtrapolationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 181 · function

```
unsigned long FbxAnimCurveBase::GetPreExtrapolationCount() const
```

AST · строки 181–181

```
181 Возвращает mPreExtrapolationCount
```

<a id="sym-1814953"></a>

## FbxAnimCurveBase::SetPostExtrapolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 186 · prototype

```
void FbxAnimCurveBase::SetPostExtrapolation(EExtrapolationType pExtrapolation)
```

Комментарий исходника

```
Set post-extrapolation mode.
\param pExtrapolation The post-extrapolation mode to set.
```

<a id="sym-1814954"></a>

## FbxAnimCurveBase::GetPostExtrapolation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 191 · function

```
EExtrapolationType FbxAnimCurveBase::GetPostExtrapolation() const
```

AST · строки 191–191

```
191 Возвращает mPostExtrapolation
```

<a id="sym-1814955"></a>

## FbxAnimCurveBase::SetPostExtrapolationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 197 · prototype

```
void FbxAnimCurveBase::SetPostExtrapolationCount(unsigned long pCount)
```

Комментарий исходника

```
Set post-extrapolation count.
\param pCount Number of repetitions if post-extrapolation mode is
              REPETITION or MIRROR_REPETITION.
```

<a id="sym-1814956"></a>

## FbxAnimCurveBase::GetPostExtrapolationCount

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 203 · function

```
unsigned long FbxAnimCurveBase::GetPostExtrapolationCount() const
```

AST · строки 203–203

```
203 Возвращает mPostExtrapolationCount
```

<a id="sym-1814957"></a>

## FbxAnimCurveBase::Evaluate

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 218 · prototype

```
float FbxAnimCurveBase::Evaluate(FbxTime pTime,int * pLast=NULL)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814958"></a>

## FbxAnimCurveBase::EvaluateIndex

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 226 · prototype

```
float FbxAnimCurveBase::EvaluateIndex(double pIndex)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814959"></a>

## FbxAnimCurveBase::GetTimeInterval

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 239 · prototype

```
bool FbxAnimCurveBase::GetTimeInterval(FbxTimeSpan & pTimeInterval)
```

Комментарий исходника

```
Find out start and end time of the animation curve.
This function retrieves the Curve's time span.
\param pTimeInterval Reference to receive start time and end time.
\return \c true on success, \c false otherwise.
```

<a id="sym-1814960"></a>

## FbxAnimCurveBase::Copy

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 246 · prototype

```
FbxObject & FbxAnimCurveBase::Copy(const FbxObject & pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814961"></a>

## FbxAnimCurveBase::Store

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 247 · prototype

```
bool FbxAnimCurveBase::Store(FbxIO * pFileObject,bool pLegacyVersion=false)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814962"></a>

## FbxAnimCurveBase::Retrieve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 248 · prototype

```
bool FbxAnimCurveBase::Retrieve(FbxIO * pFileObject)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814963"></a>

## FbxAnimCurveBase::ExtrapolationSyncCallback

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 249 · prototype

```
void FbxAnimCurveBase::ExtrapolationSyncCallback()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814964"></a>

## FbxAnimCurveBase::Construct

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvebase.h, строка 252 · prototype

```
void FbxAnimCurveBase::Construct(const FbxObject * pFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814965"></a>

## FbxAnimCurveFilter::FbxAnimCurveFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 79 · prototype

```
FbxAnimCurveFilter::FbxAnimCurveFilter()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1814966"></a>

## FbxAnimCurveFilter::~FbxAnimCurveFilter

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 82 · function

```
FbxAnimCurveFilter::~FbxAnimCurveFilter()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1814967"></a>

## FbxAnimCurveFilter::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 91 · function

```
const char * FbxAnimCurveFilter::GetName() const
```

AST · строки 91–91

```
91 Возвращает NULL
```

<a id="sym-1814968"></a>

## FbxAnimCurveFilter::GetStartTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 97 · function

```
FbxTime & FbxAnimCurveFilter::GetStartTime()
```

Границы Ctags · строки 97–97

```
97 Возвращает mStart
```

<a id="sym-1814969"></a>

## FbxAnimCurveFilter::SetStartTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 103 · function

```
void FbxAnimCurveFilter::SetStartTime(FbxTime & pTime)
```

Выполняет присваивание mStart из pTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в mStart значение pTime
```

<a id="sym-1814970"></a>

## FbxAnimCurveFilter::GetStopTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 109 · function

```
FbxTime & FbxAnimCurveFilter::GetStopTime()
```

Границы Ctags · строки 109–109

```
109 Возвращает mStop
```

<a id="sym-1814971"></a>

## FbxAnimCurveFilter::SetStopTime

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 115 · function

```
void FbxAnimCurveFilter::SetStopTime(FbxTime & pTime)
```

Выполняет присваивание mStop из pTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–115

```
115 Записывает в mStop значение pTime
```

<a id="sym-1814972"></a>

## FbxAnimCurveFilter::GetStartKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 122 · prototype

```
int FbxAnimCurveFilter::GetStartKey(FbxAnimCurve & pCurve) const
```

Комментарий исходника

```
Get the index of start key on the given curve. This is the index of the first key
after (or on) the filter's start time.
\param pCurve     Curve on which we want to retrieve the start key.
\return           Index of the start key.
```

<a id="sym-1814973"></a>

## FbxAnimCurveFilter::GetStopKey

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 129 · prototype

```
int FbxAnimCurveFilter::GetStopKey(FbxAnimCurve & pCurve) const
```

Комментарий исходника

```
Get the index of stop key on the given curve. This is the index of the last key
before (or on) the filter's stop time.
\param pCurve     Curve on which we want to retrieve the stop key.
\return           Index of the stop key.
```

<a id="sym-1814974"></a>

## FbxAnimCurveFilter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 136 · prototype

```
bool FbxAnimCurveFilter::NeedApply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if any curve on the animation stack needs an application of the filter.
\param pAnimStack     Animation stack where to retrieve the animation curves
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if at least one animated property needs an application of the filter.
```

<a id="sym-1814975"></a>

## FbxAnimCurveFilter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 144 · prototype

```
bool FbxAnimCurveFilter::NeedApply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if all the animated properties of the object need an application of the filter.
\param pObj           Object containing the properties to test.
\param pAnimStack     Animation stack where to retrieve the animation curves
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if at least one animated property needs an application of the filter.
```

<a id="sym-1814976"></a>

## FbxAnimCurveFilter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 153 · prototype

```
bool FbxAnimCurveFilter::NeedApply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if the animation curve node needs an application of the filter.
\param pCurveNode     Curve node to test.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the animation curve node needs an application of the filter.
\remarks              This method collects all the FbxAnimCurve objects connected to the curve node
                      and calls NeedApply(FbxAnimCurve**, int)
```

<a id="sym-1814977"></a>

## FbxAnimCurveFilter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 161 · prototype

```
bool FbxAnimCurveFilter::NeedApply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if the given animation curve need an application of the filter.
\param pCurve     Array of curves to test if they need the and application of the filter.
\param pCount     Number of curves in array.
\param pStatus    The FbxStatus object to hold error codes.
\return           \c true if at least one animation curve in the array needs an application of the filter.
```

<a id="sym-1814978"></a>

## FbxAnimCurveFilter::NeedApply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 168 · prototype

```
bool FbxAnimCurveFilter::NeedApply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Check if an animation curve need an application of the filter.
\param pCurve     Curve to test if it needs application of filter.
\param pStatus    The FbxStatus object to hold error codes.
\return           \c true if the animation curve needs an application of the filter.
```

<a id="sym-1814979"></a>

## FbxAnimCurveFilter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 175 · prototype

```
bool FbxAnimCurveFilter::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter to all the curves stored in the animation stack.
\param pAnimStack     Animation stack where to retrieve the animation curves
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1814980"></a>

## FbxAnimCurveFilter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 183 · prototype

```
bool FbxAnimCurveFilter::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter to all the animated properties of the object.
\param pObj           Object containing the animated properties to which the filter is applied.
\param pAnimStack     Animation stack where to retrieve the animation curves
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1814981"></a>

## FbxAnimCurveFilter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 192 · prototype

```
bool FbxAnimCurveFilter::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on all the curves of an animation curve node.
\param pCurveNode     Curve node to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              This method collects all the FbxAnimCurve objects connected to the curve node
                      and calls Apply(FbxAnimCurve**, int)
```

<a id="sym-1814982"></a>

## FbxAnimCurveFilter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 200 · prototype

```
bool FbxAnimCurveFilter::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on an array of animation curves.
\param pCurve     Array of curves to which the filter is applied.
\param pCount     Number of curves in the array.
\param pStatus    The FbxStatus object to hold error codes.
\return           \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1814983"></a>

## FbxAnimCurveFilter::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 207 · prototype

```
bool FbxAnimCurveFilter::Apply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1814984"></a>

## FbxAnimCurveFilter::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 211 · function

```
void FbxAnimCurveFilter::Reset()
```

AST · строки 211–215

```
213 Записывает в mStart значение FBXSDK_TIME_MINUS_INFINITE
214 Записывает в mStop значение FBXSDK_TIME_INFINITE
```

<a id="sym-1814985"></a>

## FbxAnimCurveFilter::GetContinuousOffset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 221 · prototype

```
bool FbxAnimCurveFilter::GetContinuousOffset(FbxRotationOrder & pOrder,FbxVector4 & pOffset,FbxVector4 & pNew,FbxVector4 & pOld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814986"></a>

## FbxAnimCurveFilter::GetKFCurvesFromAnimCurve

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 224 · prototype

```
void FbxAnimCurveFilter::GetKFCurvesFromAnimCurve(FbxAnimCurve ** pSrc,int pSrcCount,KFCurve ** pDst,int & pDstCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1814987"></a>

## FbxAnimCurveFilter::UpdateProgressInformation

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 227 · function

```
void FbxAnimCurveFilter::UpdateProgressInformation(FbxTime,FbxTime)
```

Границы Ctags · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1814988"></a>

## FbxAnimCurveFilterConstantKeyReducer::FbxAnimCurveFilterConstantKeyReducer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 246 · prototype

```
FbxAnimCurveFilterConstantKeyReducer::FbxAnimCurveFilterConstantKeyReducer()
```

Комментарий исходника

```
! Constructor.
```

<a id="sym-1814989"></a>

## FbxAnimCurveFilterConstantKeyReducer::~FbxAnimCurveFilterConstantKeyReducer

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 249 · function

```
FbxAnimCurveFilterConstantKeyReducer::~FbxAnimCurveFilterConstantKeyReducer()
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1814990"></a>

## FbxAnimCurveFilterConstantKeyReducer::GetName

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 254 · prototype

```
const char * FbxAnimCurveFilterConstantKeyReducer::GetName() const
```

Комментарий исходника

```
Get the name of the filter.
\return     Pointer to name.
```

<a id="sym-1814991"></a>

## FbxAnimCurveFilterConstantKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 260 · function

```
bool FbxAnimCurveFilterConstantKeyReducer::Apply(FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает FbxAnimCurveFilter::Apply(pAnimStack, pStatus)
```

<a id="sym-1814992"></a>

## FbxAnimCurveFilterConstantKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 261 · function

```
bool FbxAnimCurveFilterConstantKeyReducer::Apply(FbxObject * pObj,FbxAnimStack * pAnimStack,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pObj, pAnimStack, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает FbxAnimCurveFilter::Apply(pObj, pAnimStack, pStatus)
```

<a id="sym-1814993"></a>

## FbxAnimCurveFilterConstantKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 262 · function

```
bool FbxAnimCurveFilterConstantKeyReducer::Apply(FbxAnimCurve ** pCurve,int pCount,FbxStatus * pStatus=NULL)
```

Возвращает результат FbxAnimCurveFilter::Apply с аргументами pCurve, pCount, pStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает FbxAnimCurveFilter::Apply(pCurve, pCount, pStatus)
```

<a id="sym-1814994"></a>

## FbxAnimCurveFilterConstantKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 272 · prototype

```
bool FbxAnimCurveFilterConstantKeyReducer::Apply(FbxAnimCurveNode & pCurveNode,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on all the curves of an animation curve node.
\param pCurveNode     Curve node to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
\remarks              This method collects all the FbxAnimCurve objects connected to the curve node
                      and calls Apply(FbxAnimCurve**, int)
```

<a id="sym-1814995"></a>

## FbxAnimCurveFilterConstantKeyReducer::Apply

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 279 · prototype

```
bool FbxAnimCurveFilterConstantKeyReducer::Apply(FbxAnimCurve & pCurve,FbxStatus * pStatus=NULL)
```

Комментарий исходника

```
Apply filter on an animation curve.
\param pCurve         Curve to which the filter is applied.
\param pStatus        The FbxStatus object to hold error codes.
\return               \c true if the curve filtering operation was successful, \c false otherwise.
```

<a id="sym-1814996"></a>

## FbxAnimCurveFilterConstantKeyReducer::Reset

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 283 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::Reset()
```

Комментарий исходника

```
Reset the filter to its default parameters.
```

<a id="sym-1814997"></a>

## FbxAnimCurveFilterConstantKeyReducer::GetDerivativeTolerance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 288 · prototype

```
double FbxAnimCurveFilterConstantKeyReducer::GetDerivativeTolerance() const
```

Комментарий исходника

```
Get the current derivative tolerance.
\return     The value of the current derivative tolerance.
```

<a id="sym-1814998"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetDerivativeTolerance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 293 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetDerivativeTolerance(double pValue)
```

Комментарий исходника

```
Set the derivative tolerance.
\param pValue     Value derivative tolerance.
```

<a id="sym-1814999"></a>

## FbxAnimCurveFilterConstantKeyReducer::GetValueTolerance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 298 · prototype

```
double FbxAnimCurveFilterConstantKeyReducer::GetValueTolerance() const
```

Комментарий исходника

```
Get the tolerance value.
\return     The tolerance value.
```

<a id="sym-1815000"></a>

## FbxAnimCurveFilterConstantKeyReducer::SetValueTolerance

Source/ThirdParty/FBX/2020.2/include/fbxsdk/scene/animation/fbxanimcurvefilters.h, строка 303 · prototype

```
void FbxAnimCurveFilterConstantKeyReducer::SetValueTolerance(double pValue)
```

Комментарий исходника

```
Set the tolerance value.
\param pValue     Tolerance value.
```

