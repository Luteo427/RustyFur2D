# Записи 1486001–1487000

[По модулям](README.md) · [Предыдущий том](symbols-1486.md) · [Следующий том](symbols-1488.md)

<a id="sym-1486001"></a>

## dtNavMesh::getTileAndPolyByRef

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 678 · prototype

```
dtStatus dtNavMesh::getTileAndPolyByRef(const dtPolyRef ref,const dtMeshTile ** tile,const dtPoly ** poly) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485123)

Комментарий исходника

```
Gets the tile and polygon for the specified polygon reference.
@param[in]		ref		The reference for the a polygon.
@param[out]	tile	The tile containing the polygon.
@param[out]	poly	The polygon.
@return The status flags for the operation.
```

<a id="sym-1486002"></a>

## dtNavMesh::getTileAndPolyByRefUnsafe

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 684 · prototype

```
void dtNavMesh::getTileAndPolyByRefUnsafe(const dtPolyRef ref,const dtMeshTile ** tile,const dtPoly ** poly) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485124)

Комментарий исходника

```
Returns the tile and polygon for the specified polygon reference.
@param[in]		ref		A known valid reference for a polygon.
@param[out]	tile	The tile containing the polygon.
@param[out]	poly	The polygon.
```

<a id="sym-1486003"></a>

## dtNavMesh::isValidPolyRef

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 689 · prototype

```
bool dtNavMesh::isValidPolyRef(dtPolyRef ref) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485125)

Комментарий исходника

```
Checks the validity of a polygon reference.
@param[in]	ref		The polygon reference to check.
@return True if polygon reference is valid for the navigation mesh.
```

<a id="sym-1486004"></a>

## dtNavMesh::getPolyRefBase

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 694 · prototype

```
dtPolyRef dtNavMesh::getPolyRefBase(const dtMeshTile * tile) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485128)

Комментарий исходника

```
Gets the polygon reference for the tile's base polygon.
@param[in]	tile		The tile.
@return The polygon reference for the base polygon in the specified tile.
```

<a id="sym-1486005"></a>

## dtNavMesh::getClusterRefBase

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 699 · prototype

```
dtClusterRef dtNavMesh::getClusterRefBase(const dtMeshTile * tile) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485129)

Комментарий исходника

```
Gets the cluster reference for the tile's base cluster.
@param[in]	tile		The tile.
@return The cluster reference for the base cluster in the specified tile.
```

<a id="sym-1486006"></a>

## dtNavMesh::getOffMeshConnectionPolyEndPoints

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 708 · prototype

```
dtStatus dtNavMesh::getOffMeshConnectionPolyEndPoints(dtPolyRef prevRef,dtPolyRef polyRef,const dtReal * currentPos,dtReal * startPos,dtReal * endPos) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485133)

Комментарий исходника

```
Gets the endpoints for an off-mesh connection, ordered by "direction of travel".
@param[in]		prevRef		The reference of the polygon before the connection.
@param[in]		polyRef		The reference of the off-mesh connection polygon.
@param[in]		currentPos	Position before entering off-mesh connection [(x, y, z)]
@param[out]	startPos	The start position of the off-mesh connection. [(x, y, z)]
@param[out]	endPos		The end position of the off-mesh connection. [(x, y, z)]
@return The status flags for the operation.
```

<a id="sym-1486007"></a>

## dtNavMesh::getOffMeshConnectionByRef

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 713 · prototype

```
const dtOffMeshConnection * dtNavMesh::getOffMeshConnectionByRef(dtPolyRef ref) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485134)

Комментарий исходника

```
Gets the specified off-mesh connection: point type.
@param[in]	ref		The polygon reference of the off-mesh connection.
@return The specified off-mesh connection, or null if the polygon reference is not valid.
```

<a id="sym-1486008"></a>

## dtNavMesh::updateOffMeshConnectionByUserId

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 718 · prototype

```
void dtNavMesh::updateOffMeshConnectionByUserId(unsigned long long int userId,unsigned char newArea,unsigned short newFlags)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485137)

Комментарий исходника

```
Updates area and flags for specified off-mesh connection: point type
@param[in] userId	User Id of connection
@param[in] newArea	Area code to apply
```

<a id="sym-1486009"></a>

## dtNavMesh::getOffMeshSegmentConnectionByRef

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 725 · prototype

```
const dtOffMeshSegmentConnection * dtNavMesh::getOffMeshSegmentConnectionByRef(dtPolyRef ref) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485135)

Комментарий исходника

```
Gets the specified off-mesh connection: segment type
@param[in]	ref		The polygon reference of the off-mesh connection.
@return The specified off-mesh connection, or null if the polygon reference is not valid.
```

<a id="sym-1486010"></a>

## dtNavMesh::updateOffMeshSegmentConnectionByUserId

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 730 · prototype

```
void dtNavMesh::updateOffMeshSegmentConnectionByUserId(unsigned int userId,unsigned char newArea,unsigned short newFlags)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485136)

Комментарий исходника

```
Updates area and flags for specified off-mesh connection: segment type
@param[in] userId	User Id of connection
@param[in] newArea	Area code to apply
```

<a id="sym-1486011"></a>

## dtNavMesh::setPolyFlags

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 744 · prototype

```
dtStatus dtNavMesh::setPolyFlags(dtPolyRef ref,unsigned short flags)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485138)

Комментарий исходника

```
Sets the user defined flags for the specified polygon.
@param[in]	ref		The polygon reference.
@param[in]	flags	The new flags for the polygon.
@return The status flags for the operation.
```

<a id="sym-1486012"></a>

## dtNavMesh::getPolyFlags

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 750 · prototype

```
dtStatus dtNavMesh::getPolyFlags(dtPolyRef ref,unsigned short * resultFlags) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485139)

Комментарий исходника

```
Gets the user defined flags for the specified polygon.
@param[in]		ref				The polygon reference.
@param[out]	resultFlags		The polygon flags.
@return The status flags for the operation.
```

<a id="sym-1486013"></a>

## dtNavMesh::setPolyArea

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 756 · prototype

```
dtStatus dtNavMesh::setPolyArea(dtPolyRef ref,unsigned char area)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485140)

Комментарий исходника

```
Sets the user defined area for the specified polygon.
@param[in]	ref		The polygon reference.
@param[in]	area	The new area id for the polygon. [Limit: < #DT_MAX_AREAS]
@return The status flags for the operation.
```

<a id="sym-1486014"></a>

## dtNavMesh::getPolyArea

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 762 · prototype

```
dtStatus dtNavMesh::getPolyArea(dtPolyRef ref,unsigned char * resultArea) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485141)

Комментарий исходника

```
Gets the user defined area for the specified polygon.
@param[in]		ref			The polygon reference.
@param[out]	resultArea	The area id for the polygon.
@return The status flags for the operation.
```

<a id="sym-1486015"></a>

## dtNavMesh::getTileStateSize

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 767 · prototype

```
int dtNavMesh::getTileStateSize(const dtMeshTile * tile) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485130)

Комментарий исходника

```
Gets the size of the buffer required by #storeTileState to store the specified tile's state.
@param[in]	tile	The tile.
@return The size of the buffer required to store the state.
```

<a id="sym-1486016"></a>

## dtNavMesh::storeTileState

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 774 · prototype

```
dtStatus dtNavMesh::storeTileState(const dtMeshTile * tile,unsigned char * data,const int maxDataSize) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485131)

Комментарий исходника

```
Stores the non-structural state of the tile in the specified buffer. (Flags, area ids, etc.)
@param[in]		tile			The tile.
@param[out]	data			The buffer to store the tile's state in.
@param[in]		maxDataSize		The size of the data buffer. [Limit: >= #getTileStateSize]
@return The status flags for the operation.
```

<a id="sym-1486017"></a>

## dtNavMesh::restoreTileState

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 781 · prototype

```
dtStatus dtNavMesh::restoreTileState(dtMeshTile * tile,const unsigned char * data,const int maxDataSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485132)

Комментарий исходника

```
Restores the state of the tile.
@param[in]	tile			The tile.
@param[in]	data			The new state. (Obtained from #storeTileState.)
@param[in]	maxDataSize		The size of the state within the data buffer.
@return The status flags for the operation.
```

<a id="sym-1486018"></a>

## dtNavMesh::encodePolyId

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 794 · function

```
dtPolyRef dtNavMesh::encodePolyId(unsigned int salt,unsigned int it,unsigned int ip) const
```

AST · строки 794–797

```
796 Возвращает ((dtPolyRef)salt << (m_polyBits+m_tileBits)) | ((dtPolyRef)it << m_polyBits) | (dtPolyRef)ip
```

<a id="sym-1486019"></a>

## dtNavMesh::decodePolyId

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 806 · function

```
void dtNavMesh::decodePolyId(dtPolyRef ref,unsigned int & salt,unsigned int & it,unsigned int & ip) const
```

AST · строки 806–814

```
808 Объявляет — const dtPolyRef saltMask = ((dtPolyRef)1<<m_saltBits)-1;
809 Объявляет — const dtPolyRef tileMask = ((dtPolyRef)1<<m_tileBits)-1;
810 Объявляет — const dtPolyRef polyMask = ((dtPolyRef)1<<m_polyBits)-1;
811 Записывает в salt значение (unsigned int)((ref >> (m_polyBits+m_tileBits)) & saltMask)
812 Записывает в it значение (unsigned int)((ref >> m_polyBits) & tileMask)
813 Записывает в ip значение (unsigned int)(ref & polyMask)
```

<a id="sym-1486020"></a>

## dtNavMesh::decodePolyIdSalt

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 820 · function

```
unsigned int dtNavMesh::decodePolyIdSalt(dtPolyRef ref) const
```

AST · строки 820–824

```
822 Объявляет — const dtPolyRef saltMask = ((dtPolyRef)1<<m_saltBits)-1;
823 Возвращает (unsigned int)((ref >> (m_polyBits+m_tileBits)) & saltMask)
```

<a id="sym-1486021"></a>

## dtNavMesh::decodePolyIdTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 830 · function

```
unsigned int dtNavMesh::decodePolyIdTile(dtPolyRef ref) const
```

AST · строки 830–834

```
832 Объявляет — const dtPolyRef tileMask = ((dtPolyRef)1<<m_tileBits)-1;
833 Возвращает (unsigned int)((ref >> m_polyBits) & tileMask)
```

<a id="sym-1486022"></a>

## dtNavMesh::decodePolyIdPoly

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 840 · function

```
unsigned int dtNavMesh::decodePolyIdPoly(dtPolyRef ref) const
```

AST · строки 840–844

```
842 Объявляет — const dtPolyRef polyMask = ((dtPolyRef)1<<m_polyBits)-1;
843 Возвращает (unsigned int)(ref & polyMask)
```

<a id="sym-1486023"></a>

## dtNavMesh::decodeClusterIdTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 849 · function

```
unsigned int dtNavMesh::decodeClusterIdTile(dtClusterRef ref) const
```

Возвращает результат decodePolyIdTile с аргументами ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–852

```
851 Возвращает decodePolyIdTile(ref)
```

<a id="sym-1486024"></a>

## dtNavMesh::decodeClusterIdCluster

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 859 · function

```
unsigned int dtNavMesh::decodeClusterIdCluster(dtClusterRef ref) const
```

Возвращает результат decodePolyIdPoly с аргументами ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает decodePolyIdPoly(ref)
```

<a id="sym-1486025"></a>

## dtNavMesh::applyWorldOffset

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 866 · prototype

```
void dtNavMesh::applyWorldOffset(const dtReal * offset)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485142)

Комментарий исходника

```
Shift navigation mesh by provided offset
```

<a id="sym-1486026"></a>

## dtNavMesh::getLink

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 869 · function

```
dtLink & dtNavMesh::getLink(dtMeshTile * tile,unsigned int linkIdx)
```

Границы Ctags · строки 869–872

```
871 Возвращает (linkIdx < (unsigned int)tile->header->maxLinkCount) ? tile->links[linkIdx] : tile->dynamicLinks[linkIdx - tile->header->maxLinkCount]
```

<a id="sym-1486027"></a>

## dtNavMesh::getLink

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 874 · function

```
const dtLink & dtNavMesh::getLink(const dtMeshTile * tile,unsigned int linkIdx) const
```

Границы Ctags · строки 874–877

```
876 Возвращает (linkIdx < (unsigned int)tile->header->maxLinkCount) ? tile->links[linkIdx] : tile->dynamicLinks[linkIdx - tile->header->maxLinkCount]
```

<a id="sym-1486028"></a>

## dtNavMesh::getClusterLink

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 881 · function

```
dtClusterLink & dtNavMesh::getClusterLink(dtMeshTile * tile,unsigned int linkIdx)
```

Границы Ctags · строки 881–884

```
883 Возвращает tile->dynamicLinksC[linkIdx - DT_CLINK_FIRST]
```

<a id="sym-1486029"></a>

## dtNavMesh::getClusterLink

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 886 · function

```
const dtClusterLink & dtNavMesh::getClusterLink(const dtMeshTile * tile,unsigned int linkIdx) const
```

Границы Ctags · строки 886–889

```
888 Возвращает tile->dynamicLinksC[linkIdx - DT_CLINK_FIRST]
```

<a id="sym-1486030"></a>

## dtNavMesh::linkOffMeshHelper

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 893 · prototype

```
void dtNavMesh::linkOffMeshHelper(dtMeshTile * tile0,unsigned int polyIdx0,const dtMeshTile * tile1,unsigned int polyIdx1,unsigned char side,unsigned char edge)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485094)

Комментарий исходника

```
Helper for creating links in off-mesh connections
```

<a id="sym-1486031"></a>

## dtNavMesh::isEmpty

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 895 · function

```
bool dtNavMesh::isEmpty() const
```

AST · строки 895–899

```
898 Возвращает (m_tileWidth > 0 && m_tileHeight > 0) == false
```

<a id="sym-1486032"></a>

## dtNavMesh::getSaltBits

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 901 · function

```
unsigned int dtNavMesh::getSaltBits() const
```

AST · строки 901–904

```
903 Возвращает m_saltBits
```

<a id="sym-1486033"></a>

## dtNavMesh::applyAreaCostOrder

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 906 · prototype

```
void dtNavMesh::applyAreaCostOrder(unsigned char * costOrder)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485143)

<a id="sym-1486034"></a>

## dtNavMesh::setDeferOffMeshLinking

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 910 · function

```
void dtNavMesh::setDeferOffMeshLinking(bool bDefer)
```

Выполняет присваивание m_bDeferOffMeshLinking из bDefer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 910–910

```
910 Записывает в m_bDeferOffMeshLinking значение bDefer
```

<a id="sym-1486035"></a>

## dtNavMesh::isDeferringOffMeshLinking

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 911 · function

```
bool dtNavMesh::isDeferringOffMeshLinking() const
```

AST · строки 911–911

```
911 Возвращает m_bDeferOffMeshLinking
```

<a id="sym-1486036"></a>

## dtNavMesh::connectDeferredOffMeshLinks

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 915 · prototype

```
void dtNavMesh::connectDeferredOffMeshLinks()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485105)

Комментарий исходника

```
Connects off-mesh point links for all tiles. Used after batch loading
when off-mesh linking was deferred via setDeferOffMeshLinking(true).
```

<a id="sym-1486037"></a>

## dtNavMesh::getNeighbourTilesCountAt

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 918 · prototype

```
int dtNavMesh::getNeighbourTilesCountAt(const int x,const int y,const int side) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485109)

Комментарий исходника

```
Returns neighbour tile count based on side of given tile.
```

<a id="sym-1486038"></a>

## dtNavMesh::getNeighbourCoords

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 920 · function

```
bool dtNavMesh::getNeighbourCoords(const int x,const int y,const int side,int & outX,int & outY) const
```

AST · строки 920–937

```
922 Записывает в outX значение x
923 Записывает в outY значение y
924 Выбор ветви — switch (side)
926   Ветка 0
926     Операция — ++outX
926     Выходит из ближайшего цикла или switch — break;
927   Ветка 1
927     Операция — ++outX
927     Операция — ++outY
927     Выходит из ближайшего цикла или switch — break;
928   Ветка 2
928     Операция — ++outY
928     Выходит из ближайшего цикла или switch — break;
929   Ветка 3
929     Операция — --outX
929     Операция — ++outY
929     Выходит из ближайшего цикла или switch — break;
930   Ветка 4
930     Операция — --outX
930     Выходит из ближайшего цикла или switch — break;
931   Ветка 5
931     Операция — --outX
931     Операция — --outY
931     Выходит из ближайшего цикла или switch — break;
932   Ветка 6
932     Операция — --outY
932     Выходит из ближайшего цикла или switch — break;
933   Ветка 7
933     Операция — ++outX
933     Операция — --outY
933     Выходит из ближайшего цикла или switch — break;
934 Операция — ;
936 Возвращает true
```

<a id="sym-1486039"></a>

## dtNavMesh::getTileIndex

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 939 · function

```
unsigned int dtNavMesh::getTileIndex(const dtMeshTile * tile) const
```

AST · строки 939–942

```
941 Возвращает (unsigned int)(tile - m_tiles)
```

<a id="sym-1486040"></a>

## dtNavMesh::getWalkableHeight

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 947 · function

```
dtReal dtNavMesh::getWalkableHeight() const
```

AST · строки 947–947

```
947 Возвращает m_params.walkableHeight
```

<a id="sym-1486041"></a>

## dtNavMesh::getWalkableRadius

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 948 · function

```
dtReal dtNavMesh::getWalkableRadius() const
```

AST · строки 948–948

```
948 Возвращает m_params.walkableRadius
```

<a id="sym-1486042"></a>

## dtNavMesh::getWalkableClimb

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 949 · function

```
dtReal dtNavMesh::getWalkableClimb() const
```

AST · строки 949–949

```
949 Возвращает m_params.walkableClimb
```

<a id="sym-1486043"></a>

## dtNavMesh::getBVQuantFactor

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 950 · function

```
dtReal dtNavMesh::getBVQuantFactor(const unsigned char resolution) const
```

AST · строки 950–950

```
950 Возвращает m_params.resolutionParams[resolution].bvQuantFactor
```

<a id="sym-1486044"></a>

## dtNavMesh::getTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 964 · prototype

```
dtMeshTile * dtNavMesh::getTile(int i)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485117)

Комментарий исходника

```
Returns pointer to tile in the tile array.
```

<a id="sym-1486045"></a>

## dtNavMesh::getTilesAt

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 967 · prototype

```
int dtNavMesh::getTilesAt(const int x,const int y,dtMeshTile ** tiles,const int maxTiles) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485111)

Комментарий исходника

```
Returns the tile at the coordinates.
```

<a id="sym-1486046"></a>

## dtNavMesh::getNeighbourTilesAt

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 971 · prototype

```
int dtNavMesh::getNeighbourTilesAt(const int x,const int y,const int side,dtMeshTile ** tiles,const int maxTiles) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485108)

Комментарий исходника

```
Returns neighbour tile based on side.
```

<a id="sym-1486047"></a>

## dtNavMesh::findConnectingPolys

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 975 · prototype

```
int dtNavMesh::findConnectingPolys(const dtReal * va,const dtReal * vb,const dtMeshTile * fromTile,int fromPolyIdx,const dtMeshTile * tile,int side,dtChunkArray<FConnectingPolyData> & cons) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485091)

Комментарий исходника

```
[UE] Returns all polygons in neighbour tile based on portal defined by the segment.
```

<a id="sym-1486048"></a>

## dtNavMesh::connectIntLinks

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 981 · prototype

```
void dtNavMesh::connectIntLinks(dtMeshTile * tile)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485096)

Комментарий исходника

```
Builds internal polygons links for a tile.
```

<a id="sym-1486049"></a>

## dtNavMesh::baseOffMeshLinks

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 983 · prototype

```
void dtNavMesh::baseOffMeshLinks(dtMeshTile * tile)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485097)

Комментарий исходника

```
Builds internal polygons links for a tile.
```

<a id="sym-1486050"></a>

## dtNavMesh::connectExtLinks

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 986 · prototype

```
void dtNavMesh::connectExtLinks(dtMeshTile * tile,dtMeshTile * target,int side,bool updateCLinks)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485093)

Комментарий исходника

```
Builds external polygon links for a tile.
```

<a id="sym-1486051"></a>

## dtNavMesh::connectExtOffMeshLinks

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 988 · prototype

```
void dtNavMesh::connectExtOffMeshLinks(dtMeshTile * tile,dtMeshTile * target,int side,bool updateCLinks)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485095)

Комментарий исходника

```
Builds external polygon links for a tile.
```

<a id="sym-1486052"></a>

## dtNavMesh::unconnectExtLinks

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 991 · prototype

```
void dtNavMesh::unconnectExtLinks(dtMeshTile * tile,dtMeshTile * target)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485092)

Комментарий исходника

```
Removes external links at specified side.
```

<a id="sym-1486053"></a>

## dtNavMesh::connectClusterLink

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 996 · prototype

```
void dtNavMesh::connectClusterLink(dtMeshTile * tile0,unsigned int cluster0,dtMeshTile * tile1,unsigned int cluster1,unsigned char flags,bool bCheckExisting=true)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485098)

Комментарий исходника

```
Try to connect clusters
```

<a id="sym-1486054"></a>

## dtNavMesh::unconnectClusterLinks

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1001 · prototype

```
void dtNavMesh::unconnectClusterLinks(dtMeshTile * tile,dtMeshTile * target)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485099)

Комментарий исходника

```
Removes cluster links at specified side.
```

<a id="sym-1486055"></a>

## dtNavMesh::queryPolygonsInTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1008 · prototype

```
int dtNavMesh::queryPolygonsInTile(const dtMeshTile * tile,const dtReal * qmin,const dtReal * qmax,dtPolyRef * polys,const int maxPolys,bool bExcludeUnwalkable=false) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485103)

Комментарий исходника

```
Queries polygons within a tile.
```

<a id="sym-1486056"></a>

## dtNavMesh::findNearestPolyInTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1011 · prototype

```
dtPolyRef dtNavMesh::findNearestPolyInTile(const dtMeshTile * tile,const dtReal * center,const dtReal * extents,dtReal * nearestPt,bool bExcludeUnwalkable=false) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485101)

Комментарий исходника

```
Find nearest polygon within a tile.
```

<a id="sym-1486057"></a>

## dtNavMesh::findCheapestNearPolyInTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1013 · prototype

```
dtPolyRef dtNavMesh::findCheapestNearPolyInTile(const dtMeshTile * tile,const dtReal * center,const dtReal * extents,dtReal * nearestPt) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485102)

<a id="sym-1486058"></a>

## dtNavMesh::closestPointOnPolyInTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1016 · prototype

```
void dtNavMesh::closestPointOnPolyInTile(const dtMeshTile * tile,unsigned int ip,const dtReal * pos,dtReal * closest) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485100)

Комментарий исходника

```
Returns closest point on polygon.
```

<a id="sym-1486059"></a>

## dtNavMesh::isTileLocInValidRange

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1023 · prototype

```
bool dtNavMesh::isTileLocInValidRange(const dtReal tx,const dtReal ty) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485119)

Комментарий исходника

```
Calculates whether the tile grid location can fit in the tile indices type (currently an int)
@param[in]	tx			Tile X coord
@param[in]	ty			Tile Y coord
```

<a id="sym-1486060"></a>

## dtNavMesh::calcTileLoc

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1024 · prototype

```
void dtNavMesh::calcTileLoc(const dtReal * pos,dtReal * tx,dtReal * ty) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485120)

<a id="sym-1486061"></a>

## dtAllocNavMesh

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1050 · prototype

```
dtNavMesh * dtAllocNavMesh()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485067)

Комментарий исходника

```
Allocates a navigation mesh object using the Detour allocator.
@return A navigation mesh that is ready for initialization, or null on failure.
@ingroup detour
```

<a id="sym-1486062"></a>

## dtFreeNavMesh

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1055 · prototype

```
void dtFreeNavMesh(dtNavMesh * navmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485068)

Комментарий исходника

```
Frees the specified navigation mesh object using the Detour allocator.
@param[in]	navmesh		A navigation mesh allocated using #dtAllocNavMesh
@ingroup detour
```

<a id="sym-1486063"></a>

## ReadTilesHelper::ReadTilesHelper

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1066 · function

```
ReadTilesHelper::ReadTilesHelper()
```

AST · строки 1066–1066

```
1066 Инициализирует — : NumAllocated(0), AllocatedTiles(nullptr)
1066 Пустое тело функции.
```

<a id="sym-1486064"></a>

## ReadTilesHelper::~ReadTilesHelper

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1067 · function

```
ReadTilesHelper::~ReadTilesHelper()
```

Передаёт управление dtFree с аргументами AllocatedTiles, DT_ALLOC_TEMP. Сам вызов записан как отдельная инструкция.

AST · строки 1067–1070

```
1069 Вызывает dtFree(AllocatedTiles, DT_ALLOC_TEMP)
```

<a id="sym-1486065"></a>

## ReadTilesHelper::PrepareArray

Source/Runtime/Navmesh/Public/Detour/DetourNavMesh.h, строка 1072 · function

```
dtMeshTile ** ReadTilesHelper::PrepareArray(int RequestedSize)
```

AST · строки 1072–1087

```
1074 Если (RequestedSize < MaxTiles)
1076   Возвращает Tiles
1079 Если (NumAllocated < RequestedSize)
1081   Вызывает dtFree(AllocatedTiles, DT_ALLOC_TEMP)
1082   Записывает в AllocatedTiles значение (dtMeshTile**)dtAlloc(RequestedSize * sizeof(dtMeshTile*), DT_ALLOC_TEMP)
1083   Записывает в NumAllocated значение AllocatedTiles != nullptr ? RequestedSize : 0
1086 Возвращает AllocatedTiles
```

<a id="sym-1486066"></a>

## dtCreateNavMeshData

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshBuilder.h, строка 166 · prototype

```
bool dtCreateNavMeshData(dtNavMeshCreateParams * params,unsigned char ** outData,int * outDataSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485152)

Комментарий исходника

```
Builds navigation mesh tile data from the provided tile creation data.
@ingroup detour
@param[in]		params		Tile creation data.
@param[out]	outData		The resulting tile data.
@param[out]	outDataSize	The size of the tile data array.
@return True if the tile data was successfully created.
```

<a id="sym-1486067"></a>

## dtNavMeshHeaderSwapEndian

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshBuilder.h, строка 171 · prototype

```
bool dtNavMeshHeaderSwapEndian(unsigned char * data,const int dataSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485154)

Комментарий исходника

```
Swaps the endianess of the tile data's header (#dtMeshHeader).
@param[in,out]	data		The tile data array.
@param[in]		dataSize	The size of the data array.
```

<a id="sym-1486068"></a>

## dtNavMeshDataSwapEndian

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshBuilder.h, строка 176 · prototype

```
bool dtNavMeshDataSwapEndian(unsigned char * data,const int dataSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485155)

Комментарий исходника

```
Swaps endianess of the tile data.
@param[in,out]	data		The tile data array.
@param[in]		dataSize	The size of the data array.
```

<a id="sym-1486069"></a>

## dtTransformTileData

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshBuilder.h, строка 187 · prototype

```
bool dtTransformTileData(unsigned char * data,const int dataSize,const int offsetX,const int offsetY,const dtReal tileWidth,const dtReal tileHeight,const dtReal rotationDeg,const dtReal bvQuantFactor)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485156)

Комментарий исходника

```
@UE BEGIN
Offset and rotate around center the data in the tile
@param[in,out]	data			Data of the tile mesh. (See: #dtCreateNavMeshData)
@param[in]		dataSize		Data size of the tile mesh.
@param[in]		offsetX			X offset in tile coordinates.
@param[in]		offsetY			Y offset in tile coordinates.
@param[in]		tileWidth		Tile width.
@param[in]		tileHeight		Tile height.
@param[in]		rotationDeg		Rotation in degrees.
```

<a id="sym-1486070"></a>

## dtComputeTileOffsetFromRotation

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshBuilder.h, строка 197 · prototype

```
void dtComputeTileOffsetFromRotation(const dtReal * position,const dtReal * rotationCenter,const dtReal rotationDeg,const dtReal tileWidth,const dtReal tileHeight,int & deltaX,int & deltaY)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485157)

Комментарий исходника

```
Compute XY offset caused by the given rotation
@param[in]		position		Position to rotate. [(x, y, z)]
@param[in]		rotationCenter	Rotation center. [(x, y, z)]
@param[in]		rotationDeg		Rotation in degrees.
@param[in]		tileWidth		Tile width.
@param[in]		tileHeight		Tile height.
@param[out]	deltaX			Offset X in tile coordinates.
@param[out]	deltaY			Offset Y in tile coordinates.
```

<a id="sym-1486071"></a>

## dtQuerySpecialLinkFilter::~dtQuerySpecialLinkFilter

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 51 · prototype

```
dtQuerySpecialLinkFilter::~dtQuerySpecialLinkFilter()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1486072"></a>

## dtQuerySpecialLinkFilter::isLinkAllowed

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 56 · function

```
bool dtQuerySpecialLinkFilter::isLinkAllowed(const unsigned long long int UserId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1486073"></a>

## dtQuerySpecialLinkFilter::isLinkAllowed

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 59 · function

```
bool dtQuerySpecialLinkFilter::isLinkAllowed(const int UserId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1486074"></a>

## dtQuerySpecialLinkFilter::initialize

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 62 · function

```
void dtQuerySpecialLinkFilter::initialize()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1486075"></a>

## dtQueryFilterData::dtQueryFilterData

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 87 · prototype

```
dtQueryFilterData::dtQueryFilterData()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485160)

<a id="sym-1486076"></a>

## dtQueryFilterData::equals

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 89 · prototype

```
bool dtQueryFilterData::equals(const dtQueryFilterData * other) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485161)

<a id="sym-1486077"></a>

## dtQueryFilterData::copyFrom

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 90 · prototype

```
void dtQueryFilterData::copyFrom(const dtQueryFilterData * source)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485162)

<a id="sym-1486078"></a>

## dtQueryFilter::dtQueryFilter

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 102 · function

```
dtQueryFilter::dtQueryFilter(bool inIsVirtual=true)
```

AST · строки 102–103

```
102 Инициализирует — : isVirtual(inIsVirtual)
103 Пустое тело функции.
```

<a id="sym-1486079"></a>

## dtQueryFilter::~dtQueryFilter

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 104 · prototype

```
dtQueryFilter::~dtQueryFilter()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1486080"></a>

## dtQueryFilter::passInlineFilter

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 109 · function

```
bool dtQueryFilter::passInlineFilter(const dtPolyRef ref,const dtMeshTile * tile,const dtPoly * poly) const
```

AST с фрагментами · строки 109–119

```
113 Возвращает (poly->flags & data.m_includeFlags) != 0 && (poly->flags & data.m_excludeFlags) == 0 && (data.m_areaCost[poly->getArea()] < DT_UNWALKABLE_POLY_COST)
115 Ветка препроцессора — #if WITH_FIXED_AREA_ENTERING_COST
116   Фрагмент с неоднозначным синтаксисом — && (data.m_areaFixedCost[poly->getArea()] < DT_UNWALKABLE_POLY_COST)
118 Операция — ;
```

<a id="sym-1486081"></a>

## dtQueryFilter::passVirtualFilter

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 122 · function

```
bool dtQueryFilter::passVirtualFilter(const dtPolyRef ref,const dtMeshTile * tile,const dtPoly * poly) const
```

Возвращает результат passInlineFilter с аргументами ref, tile, poly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–127

```
126 Возвращает passInlineFilter(ref, tile, poly)
```

<a id="sym-1486082"></a>

## dtQueryFilter::getIsVirtual

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 131 · function

```
bool dtQueryFilter::getIsVirtual() const
```

AST · строки 131–131

```
131 Возвращает isVirtual
```

<a id="sym-1486083"></a>

## dtQueryFilter::passFilter

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 137 · function

```
bool dtQueryFilter::passFilter(const dtPolyRef ref,const dtMeshTile * tile,const dtPoly * poly) const
```

AST · строки 137–142

```
141 Возвращает !isVirtual ? passInlineFilter(ref, tile, poly) : passVirtualFilter(ref, tile, poly)
```

<a id="sym-1486084"></a>

## dtQueryFilter::getInlineCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 147 · function

```
dtReal dtQueryFilter::getInlineCost(const dtReal * pa,const dtReal * pb,const dtPolyRef prevRef,const dtMeshTile * prevTile,const dtPoly * prevPoly,const dtPolyRef curRef,const dtMeshTile * curTile,const dtPoly * curPoly,const dtPolyRef nextRef,const dtMeshTile * nextTile,const dtPoly * nextPoly) const
```

AST · строки 147–160

```
152 Ветка препроцессора — #if WITH_FIXED_AREA_ENTERING_COST
153   Объявляет — const dtReal areaChangeCost = nextPoly != 0 && nextPoly->getArea() != curPoly->getArea() ? data.m_areaFixedCost[nextPoly->getArea()] : 0.f;
156   Возвращает dtVdist(pa, pb) * data.m_areaCost[curPoly->getArea()] + areaChangeCost
157   Ветка препроцессора — #else
158     Возвращает dtVdist(pa, pb) * data.m_areaCost[curPoly->getArea()]
```

<a id="sym-1486085"></a>

## dtQueryFilter::getVirtualCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 163 · function

```
dtReal dtQueryFilter::getVirtualCost(const dtReal * pa,const dtReal * pb,const dtPolyRef prevRef,const dtMeshTile * prevTile,const dtPoly * prevPoly,const dtPolyRef curRef,const dtMeshTile * curTile,const dtPoly * curPoly,const dtPolyRef nextRef,const dtMeshTile * nextTile,const dtPoly * nextPoly) const
```

Возвращает результат getInlineCost с аргументами pa, pb, prevRef, prevTile, prevPoly, curRef, curTile, curPoly, nextRef, nextTile, nextPoly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–172

```
168 Возвращает getInlineCost(pa, pb, prevRef, prevTile, prevPoly, curRef, curTile, curPoly, nextRef, nextTile, nextPoly)
```

<a id="sym-1486086"></a>

## dtQueryFilter::getVirtualCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 177 · function

```
float dtQueryFilter::getVirtualCost(const float * pa,const float * pb,const dtPolyRef prevRef,const dtMeshTile * prevTile,const dtPoly * prevPoly,const dtPolyRef curRef,const dtMeshTile * curTile,const dtPoly * curPoly,const dtPolyRef nextRef,const dtMeshTile * nextTile,const dtPoly * nextPoly) const
```

AST · строки 177–184

```
182 Вызывает check(false)
183 Возвращает 0.f
```

<a id="sym-1486087"></a>

## dtQueryFilter::getCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 202 · function

```
dtReal dtQueryFilter::getCost(const dtReal * pa,const dtReal * pb,const dtPolyRef prevRef,const dtMeshTile * prevTile,const dtPoly * prevPoly,const dtPolyRef curRef,const dtMeshTile * curTile,const dtPoly * curPoly,const dtPolyRef nextRef,const dtMeshTile * nextTile,const dtPoly * nextPoly) const
```

AST · строки 202–209

```
207 Возвращает !isVirtual ? getInlineCost(pa, pb, prevRef, prevTile, prevPoly, curRef, curTile, curPoly, nextRef, nextTile, nextPoly) : getVirtualCost(pa, pb, prevRef, prevTile, prevPoly, curRef, curTile, curPoly, nextRef, nextTile, nextPoly)
```

<a id="sym-1486088"></a>

## dtQueryFilter::getAreaCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 217 · function

```
dtReal dtQueryFilter::getAreaCost(const int i) const
```

Возвращает результат индексирования data.m_areaCost значением i. Проверка допустимости индекса внутри оператора [] зависит от типа data.m_areaCost.

AST · строки 217–217

```
217 Возвращает data.m_areaCost[i]
```

<a id="sym-1486089"></a>

## dtQueryFilter::setAreaCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 222 · function

```
void dtQueryFilter::setAreaCost(const int i,const dtReal cost)
```

AST · строки 222–222

```
222 Записывает в data.m_areaCost[i] значение cost
222 Записывает в data.lowestAreaCost значение dtMin(data.lowestAreaCost, cost)
```

<a id="sym-1486090"></a>

## dtQueryFilter::getAllAreaCosts

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 225 · function

```
const dtReal * dtQueryFilter::getAllAreaCosts() const
```

AST · строки 225–225

```
225 Возвращает data.m_areaCost
```

<a id="sym-1486091"></a>

## dtQueryFilter::getAreaFixedCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 231 · function

```
dtReal dtQueryFilter::getAreaFixedCost(const int i) const
```

Возвращает результат индексирования data.m_areaFixedCost значением i. Проверка допустимости индекса внутри оператора [] зависит от типа data.m_areaFixedCost.

AST · строки 231–231

```
231 Возвращает data.m_areaFixedCost[i]
```

<a id="sym-1486092"></a>

## dtQueryFilter::setAreaFixedCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 236 · function

```
void dtQueryFilter::setAreaFixedCost(const int i,const dtReal cost)
```

AST · строки 236–236

```
236 Записывает в data.m_areaFixedCost[i] значение cost
```

<a id="sym-1486093"></a>

## dtQueryFilter::getAllFixedAreaCosts

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 238 · function

```
const dtReal * dtQueryFilter::getAllFixedAreaCosts() const
```

AST · строки 238–238

```
238 Возвращает data.m_areaFixedCost
```

<a id="sym-1486094"></a>

## dtQueryFilter::getModifiedHeuristicScale

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 241 · function

```
dtReal dtQueryFilter::getModifiedHeuristicScale() const
```

AST · строки 241–241

```
241 Возвращает data.heuristicScale * ((data.lowestAreaCost > 0) ? data.lowestAreaCost : 1.0f)
```

<a id="sym-1486095"></a>

## dtQueryFilter::getHeuristicScale

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 245 · function

```
dtReal dtQueryFilter::getHeuristicScale() const
```

AST · строки 245–245

```
245 Возвращает data.heuristicScale
```

<a id="sym-1486096"></a>

## dtQueryFilter::setHeuristicScale

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 248 · function

```
void dtQueryFilter::setHeuristicScale(const dtReal newScale)
```

Выполняет присваивание data.heuristicScale из newScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–248

```
248 Записывает в data.heuristicScale значение newScale
```

<a id="sym-1486097"></a>

## dtQueryFilter::isValidLinkSide

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 252 · function

```
bool dtQueryFilter::isValidLinkSide(const unsigned char side) const
```

AST · строки 252–257

```
254 Возвращает (side & DT_LINK_FLAG_OFFMESH_CON) == 0 || (side & DT_LINK_FLAG_OFFMESH_CON_BIDIR) != 0 || (data.m_isBacktracking ? (side & DT_LINK_FLAG_OFFMESH_CON_BACKTRACKER) != 0 : (side & DT_LINK_FLAG_OFFMESH_CON_BACKTRACKER) == 0)
```

<a id="sym-1486098"></a>

## dtQueryFilter::setIsBacktracking

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 260 · function

```
void dtQueryFilter::setIsBacktracking(const bool isBacktracking)
```

Выполняет присваивание data.m_isBacktracking из isBacktracking. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–260

```
260 Записывает в data.m_isBacktracking значение isBacktracking
```

<a id="sym-1486099"></a>

## dtQueryFilter::getIsBacktracking

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 264 · function

```
bool dtQueryFilter::getIsBacktracking() const
```

AST · строки 264–264

```
264 Возвращает data.m_isBacktracking
```

<a id="sym-1486100"></a>

## dtQueryFilter::setShouldIgnoreClosedNodes

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 267 · function

```
void dtQueryFilter::setShouldIgnoreClosedNodes(const bool shouldIgnore)
```

Выполняет присваивание data.m_shouldIgnoreClosedNodes из shouldIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–267

```
267 Записывает в data.m_shouldIgnoreClosedNodes значение shouldIgnore
```

<a id="sym-1486101"></a>

## dtQueryFilter::getShouldIgnoreClosedNodes

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 271 · function

```
bool dtQueryFilter::getShouldIgnoreClosedNodes() const
```

AST · строки 271–271

```
271 Возвращает data.m_shouldIgnoreClosedNodes
```

<a id="sym-1486102"></a>

## dtQueryFilter::getIncludeFlags

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 277 · function

```
unsigned short dtQueryFilter::getIncludeFlags() const
```

AST · строки 277–277

```
277 Возвращает data.m_includeFlags
```

<a id="sym-1486103"></a>

## dtQueryFilter::setIncludeFlags

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 281 · function

```
void dtQueryFilter::setIncludeFlags(const unsigned short flags)
```

Выполняет присваивание data.m_includeFlags из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–281

```
281 Записывает в data.m_includeFlags значение flags
```

<a id="sym-1486104"></a>

## dtQueryFilter::getExcludeFlags

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 286 · function

```
unsigned short dtQueryFilter::getExcludeFlags() const
```

AST · строки 286–286

```
286 Возвращает data.m_excludeFlags
```

<a id="sym-1486105"></a>

## dtQueryFilter::setExcludeFlags

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 290 · function

```
void dtQueryFilter::setExcludeFlags(const unsigned short flags)
```

Выполняет присваивание data.m_excludeFlags из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–290

```
290 Записывает в data.m_excludeFlags значение flags
```

<a id="sym-1486106"></a>

## dtQueryFilter::equals

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 295 · function

```
bool dtQueryFilter::equals(const dtQueryFilter * other) const
```

AST · строки 295–295

```
295 Возвращает data.equals(&(other->data))
```

<a id="sym-1486107"></a>

## dtQueryFilter::equals

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 296 · function

```
bool dtQueryFilter::equals(const dtQueryFilter & other) const
```

AST · строки 296–296

```
296 Возвращает data.equals(&(other.data))
```

<a id="sym-1486108"></a>

## dtQueryFilter::copyFrom

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 299 · function

```
void dtQueryFilter::copyFrom(const dtQueryFilter * other)
```

AST · строки 299–299

```
299 Вызывает data.copyFrom(&(other->data))
```

<a id="sym-1486109"></a>

## dtQueryFilter::copyFrom

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 300 · function

```
void dtQueryFilter::copyFrom(const dtQueryFilter & other)
```

AST · строки 300–300

```
300 Вызывает data.copyFrom(&(other.data))
```

<a id="sym-1486110"></a>

## dtQueryResultPack::dtQueryResultPack

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 311 · function

```
dtQueryResultPack::dtQueryResultPack()
```

AST · строки 311–311

```
311 Инициализирует — : ref(0), cost(0), flag(0)
311 Пустое тело функции.
```

<a id="sym-1486111"></a>

## dtQueryResultPack::dtQueryResultPack

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 312 · prototype

```
dtQueryResultPack::dtQueryResultPack(dtPolyRef inRef,dtReal inCost,const dtReal * inPos,unsigned int inFlag)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485166)

<a id="sym-1486112"></a>

## dtQueryResult::reserve

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 317 · function

```
void dtQueryResult::reserve(int n)
```

AST · строки 317–317

```
317 Вызывает data.resize(n)
317 Вызывает data.resize(0)
```

<a id="sym-1486113"></a>

## dtQueryResult::size

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 318 · function

```
int dtQueryResult::size() const
```

Возвращает результат data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает data.size()
```

<a id="sym-1486114"></a>

## dtQueryResult::getRef

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 320 · function

```
dtPolyRef dtQueryResult::getRef(int idx) const
```

AST · строки 320–320

```
320 Возвращает data[idx].ref
```

<a id="sym-1486115"></a>

## dtQueryResult::getCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 321 · function

```
dtReal dtQueryResult::getCost(int idx) const
```

AST · строки 321–321

```
321 Возвращает data[idx].cost
```

<a id="sym-1486116"></a>

## dtQueryResult::getPos

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 322 · function

```
const dtReal * dtQueryResult::getPos(int idx) const
```

AST · строки 322–322

```
322 Возвращает data[idx].pos
```

<a id="sym-1486117"></a>

## dtQueryResult::getFlag

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 323 · function

```
unsigned int dtQueryResult::getFlag(int idx) const
```

AST · строки 323–323

```
323 Возвращает data[idx].flag
```

<a id="sym-1486118"></a>

## dtQueryResult::getPos

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 324 · prototype

```
void dtQueryResult::getPos(int idx,dtReal * pos)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485167)

<a id="sym-1486119"></a>

## dtQueryResult::copyRefs

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 326 · prototype

```
void dtQueryResult::copyRefs(dtPolyRef * refs,int nmax)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485169)

<a id="sym-1486120"></a>

## dtQueryResult::copyCosts

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 327 · prototype

```
void dtQueryResult::copyCosts(dtReal * costs,int nmax)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485170)

<a id="sym-1486121"></a>

## dtQueryResult::copyPos

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 328 · prototype

```
void dtQueryResult::copyPos(dtReal * pos,int nmax)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485171)

<a id="sym-1486122"></a>

## dtQueryResult::copyFlags

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 329 · prototype

```
void dtQueryResult::copyFlags(unsigned char * flags,int nmax)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485172)

<a id="sym-1486123"></a>

## dtQueryResult::copyFlags

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 330 · prototype

```
void dtQueryResult::copyFlags(unsigned int * flags,int nmax)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485173)

<a id="sym-1486124"></a>

## dtQueryResult::addItem

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 335 · function

```
int dtQueryResult::addItem(dtPolyRef ref,dtReal cost,const dtReal * pos,unsigned int flag)
```

AST · строки 335–335

```
335 Вызывает data.push(dtQueryResultPack(ref, cost, pos, flag))
335 Возвращает data.size() - 1
```

<a id="sym-1486125"></a>

## dtQueryResult::setRef

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 337 · function

```
void dtQueryResult::setRef(int idx,dtPolyRef ref)
```

AST · строки 337–337

```
337 Записывает в data[idx].ref значение ref
```

<a id="sym-1486126"></a>

## dtQueryResult::setCost

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 338 · function

```
void dtQueryResult::setCost(int idx,dtReal cost)
```

AST · строки 338–338

```
338 Записывает в data[idx].cost значение cost
```

<a id="sym-1486127"></a>

## dtQueryResult::setFlag

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 339 · function

```
void dtQueryResult::setFlag(int idx,unsigned int flag)
```

AST · строки 339–339

```
339 Записывает в data[idx].flag значение flag
```

<a id="sym-1486128"></a>

## dtQueryResult::setPos

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 340 · prototype

```
void dtQueryResult::setPos(int idx,const dtReal * pos)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485168)

<a id="sym-1486129"></a>

## dtNavMeshQuery::dtNavMeshQuery

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 351 · prototype

```
dtNavMeshQuery::dtNavMeshQuery()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485174)

<a id="sym-1486130"></a>

## dtNavMeshQuery::~dtNavMeshQuery

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 352 · prototype

```
dtNavMeshQuery::~dtNavMeshQuery()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485175)

<a id="sym-1486131"></a>

## dtNavMeshQuery::init

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 359 · prototype

```
dtStatus dtNavMeshQuery::init(const dtNavMesh * nav,const int maxNodes,dtQuerySpecialLinkFilter * linkFilter=0)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485176)

Комментарий исходника

```
Initializes the query object.
@param[in]		nav			Pointer to the dtNavMesh object to use for all queries.
@param[in]		maxNodes	Maximum number of search nodes. [Limits: 0 < value <= 65536]
@param[in]		linkFilter	Special link filter used for every query
@returns The status flags for the query.
```

<a id="sym-1486132"></a>

## dtNavMeshQuery::updateLinkFilter

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 362 · prototype

```
void dtNavMeshQuery::updateLinkFilter(dtQuerySpecialLinkFilter * linkFilter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485177)

Комментарий исходника

```
UE: updates special link filter for this query
```

<a id="sym-1486133"></a>

## dtNavMeshQuery::findPath

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 376 · prototype

```
dtStatus dtNavMeshQuery::findPath(dtPolyRef startRef,dtPolyRef endRef,const dtReal * startPos,const dtReal * endPos,const dtReal costLimit,const dtQueryFilter * filter,dtQueryResult & result,dtReal * totalCost) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485197)

Комментарий исходника

```
Finds a path from the start polygon to the end polygon.
@param[in]		startRef	The reference id of the start polygon.
@param[in]		endRef		The reference id of the end polygon.
@param[in]		startPos	A position within the start polygon. [(x, y, z)]
@param[in]		endPos		A position within the end polygon. [(x, y, z)]
@param[in]		costLimit	Cost limit of nodes allowed to be added to the open list	//@UE
@param[in]		filter		The polygon filter to apply to the query.
@param[out]	result		Results for path corridor, fills in refs and costs for each poly from start to end
@param[out]	totalCost			If provided will get filled will total cost of path
```

<a id="sym-1486134"></a>

## dtNavMeshQuery::findStraightPath

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 389 · prototype

```
dtStatus dtNavMeshQuery::findStraightPath(const dtReal * startPos,const dtReal * endPos,const dtPolyRef * path,const int pathSize,dtQueryResult & result,const int options=0) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485205)

Комментарий исходника

```
Finds the straight path from the start to the end position within the polygon corridor.
@param[in]		startPos			Path start position. [(x, y, z)]
@param[in]		endPos				Path end position. [(x, y, z)]
@param[in]		path				An array of polygon references that represent the path corridor.
@param[in]		pathSize			The number of polygons in the @p path array.
@param[out]	result				Fills in positions, refs and flags
@param[in]		options				Query options. (see: #dtStraightPathOptions)
@returns The status flags for the query.
```

<a id="sym-1486135"></a>

## dtNavMeshQuery::initSlicedFindPath

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 410 · prototype

```
dtStatus dtNavMeshQuery::initSlicedFindPath(dtPolyRef startRef,dtPolyRef endRef,const dtReal * startPos,const dtReal * endPos,const dtReal costLimit,const bool requireNavigableEndLocation,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485199)

Комментарий исходника

```
Initializes a sliced path query.
@param[in]		startRef					The refrence id of the start polygon.
@param[in]		endRef						The reference id of the end polygon.
@param[in]		startPos					A position within the start polygon. [(x, y, z)]
@param[in]		endPos						A position within the end polygon. [(x, y, z)]
@param[in]		costLimit					Cost limit of nodes allowed to be added to the open list	//@UE
@param[in]		requireNavigableEndLocation	Define if the end location is required to be a valid navmesh polygon //@UE
@param[in]		filter						The polygon filter to apply to the query.
@returns The status flags for the query.
```

<a id="sym-1486136"></a>

## dtNavMeshQuery::updateSlicedFindPath

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 418 · prototype

```
dtStatus dtNavMeshQuery::updateSlicedFindPath(const int maxIter,int * doneIters)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485200)

Комментарий исходника

```
Updates an in-progress sliced path query.
@param[in]		maxIter		The maximum number of iterations to perform.
@param[out]	doneIters	The actual number of iterations completed. [opt]
@returns The status flags for the query.
```

<a id="sym-1486137"></a>

## dtNavMeshQuery::finalizeSlicedFindPath

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 426 · prototype

```
dtStatus dtNavMeshQuery::finalizeSlicedFindPath(dtPolyRef * path,int * pathCount,const int maxPath)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485201)

Комментарий исходника

```
Finalizes and returns the results of a sliced path query.
@param[out]	path		An ordered list of polygon references representing the path. (Start to end.)
[(polyRef) * @p pathCount]
@param[out]	pathCount	The number of polygons returned in the @p path array.
@param[in]		maxPath		The max number of polygons the path array can hold. [Limit: >= 1]
@returns The status flags for the query.
```

<a id="sym-1486138"></a>

## dtNavMeshQuery::finalizeSlicedFindPathPartial

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 437 · prototype

```
dtStatus dtNavMeshQuery::finalizeSlicedFindPathPartial(const dtPolyRef * existing,const int existingSize,dtPolyRef * path,int * pathCount,const int maxPath)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485202)

Комментарий исходника

```
Finalizes and returns the results of an incomplete sliced path query, returning the path to the furthest
polygon on the existing path that was visited during the search.
@param[out]	existing		An array of polygon references for the existing path.
@param[out]	existingSize	The number of polygon in the @p existing array.
@param[out]	path			An ordered list of polygon references representing the path. (Start to end.)
[(polyRef) * @p pathCount]
@param[out]	pathCount		The number of polygons returned in the @p path array.
@param[in]		maxPath			The max number of polygons the @p path array can hold. [Limit: >= 1]
@returns The status flags for the query.
```

<a id="sym-1486139"></a>

## dtNavMeshQuery::findPolysAroundCircle

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 456 · prototype

```
dtStatus dtNavMeshQuery::findPolysAroundCircle(dtPolyRef startRef,const dtReal * centerPos,const dtReal radius,const dtQueryFilter * filter,dtPolyRef * resultRef,dtPolyRef * resultParent,dtReal * resultCost,int * resultCount,const int maxResult) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485212)

Комментарий исходника

```
Finds the polygons along the navigation graph that touch the specified circle.
@param[in]		startRef		The reference id of the polygon where the search starts.
@param[in]		centerPos		The center of the search circle. [(x, y, z)]
@param[in]		radius			The radius of the search circle.
@param[in]		filter			The polygon filter to apply to the query.
@param[out]	resultRef		The reference ids of the polygons touched by the circle. [opt]
@param[out]	resultParent	The reference ids of the parent polygons for each result.
Zero if a result polygon has no parent. [opt]
@param[out]	resultCost		The search cost from @p centerPos to the polygon. [opt]
@param[out]	resultCount		The number of polygons found.
@param[in]		maxResult		The maximum number of polygons the result arrays can hold.
@returns The status flags for the query.
```

<a id="sym-1486140"></a>

## dtNavMeshQuery::findPolysAroundShape

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 474 · prototype

```
dtStatus dtNavMeshQuery::findPolysAroundShape(dtPolyRef startRef,const dtReal * verts,const int nverts,const dtQueryFilter * filter,dtPolyRef * resultRef,dtPolyRef * resultParent,dtReal * resultCost,int * resultCount,const int maxResult) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485213)

Комментарий исходника

```
Finds the polygons along the naviation graph that touch the specified convex polygon.
@param[in]		startRef		The reference id of the polygon where the search starts.
@param[in]		verts			The vertices describing the convex polygon. (CCW)
[(x, y, z) * @p nverts]
@param[in]		nverts			The number of vertices in the polygon.
@param[in]		filter			The polygon filter to apply to the query.
@param[out]	resultRef		The reference ids of the polygons touched by the search polygon. [opt]
@param[out]	resultParent	The reference ids of the parent polygons for each result. Zero if a
result polygon has no parent. [opt]
@param[out]	resultCost		The search cost from the centroid point to the polygon. [opt]
@param[out]	resultCount		The number of polygons found.
@param[in]		maxResult		The maximum number of polygons the result arrays can hold.
@returns The status flags for the query.
```

<a id="sym-1486141"></a>

## dtNavMeshQuery::findPolysInPathDistance

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 489 · prototype

```
dtStatus dtNavMeshQuery::findPolysInPathDistance(dtPolyRef startRef,const dtReal * centerPos,const dtReal pathDistance,const dtQueryFilter * filter,dtPolyRef * resultRef,int * resultCount,const int maxResult) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485214)

Комментарий исходника

```
@UE BEGIN
Finds the polygons along the navigation graph that are no more than given path length away from centerPos.
@param[in]		startRef		The reference id of the polygon where the search starts.
@param[in]		centerPos		The center of the search circle. [(x, y, z)]
@param[in]		pathDistance	The path distance limit of the search
@param[in]		filter			The polygon filter to apply to the query.
@param[out]	resultRef		The reference ids of the polygons touched by the circle. [opt]
@param[out]	resultCount		The number of polygons found. [opt]
@param[in]		maxResult		The maximum number of polygons the result arrays can hold.
@returns The status flags for the querydtReal
```

<a id="sym-1486142"></a>

## dtNavMeshQuery::findNearestPoly

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 505 · prototype

```
dtStatus dtNavMeshQuery::findNearestPoly(const dtReal * center,const dtReal * extents,const dtQueryFilter * filter,dtPolyRef * nearestRef,dtReal * nearestPt,const dtReal * referencePt=0) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485191)

Комментарий исходника

```
Finds the polygon nearest to the specified center point.
@param[in]		center		The center of the search box. [(x, y, z)]
@param[in]		extents		The search distance along each axis. [(x, y, z)]
@param[in]		filter		The polygon filter to apply to the query.
@param[out]	nearestRef	The reference id of the nearest polygon.
@param[out]	nearestPt	The nearest point on the polygon. [opt] [(x, y, z)]
@param[in]		referencePt	If supplied replaces @param center in terms of distance measurements. Note that extents are not precise when using a referencePt. [opt] [(x, y, z)]
@returns The status flags for the query.
```

<a id="sym-1486143"></a>

## dtNavMeshQuery::findNearestPoly2D

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 518 · prototype

```
dtStatus dtNavMeshQuery::findNearestPoly2D(const dtReal * center,const dtReal * extents,const dtQueryFilter * filter,dtPolyRef * outProjectedRef,dtReal * outProjectedPt,const dtReal * referencePt=0,dtReal tolerance=0) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485192)

Комментарий исходника

```
Finds the polygon 2D-nearest to the specified center point.
@param[in]		center		The center of the search box. [(x, y, z)]
@param[in]		extents		The search distance along each axis. [(x, y, z)]
@param[in]		filter		The polygon filter to apply to the query.
@param[out]	nearestRef	The reference id of the nearest polygon.
@param[out]	nearestPt	The nearest point on the polygon. [opt] [(x, y, z)]
@param[in]		referencePt	If supplied replaces @param center in terms of distance measurements. Note that extents are not precise when using a referencePt. [opt] [(x, y, z)]
@param[in]		tolerance	Radius around best 2D point for picking vertical match
@returns The status flags for the query.
```

<a id="sym-1486144"></a>

## dtNavMeshQuery::findNearestContainingPoly

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 530 · prototype

```
dtStatus dtNavMeshQuery::findNearestContainingPoly(const dtReal * center,const dtReal * extents,const dtQueryFilter * filter,dtPolyRef * nearestRef,dtReal * nearestPt) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485193)

Комментарий исходника

```
Finds the nearest polygon in height containing the specified center point.
@param[in]		center		The center of the search box. [(x, y, z)]
@param[in]		extents		The search distance along each axis. [(x, y, z)]
@param[in]		filter		The polygon filter to apply to the query.
@param[out]	nearestRef	The reference id of the nearest polygon.
@param[out]	nearestPt	The nearest point on the polygon. [opt] [(x, y, z)]
@returns The status flags for the query.
```

<a id="sym-1486145"></a>

## dtNavMeshQuery::queryPolygons

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 543 · prototype

```
dtStatus dtNavMeshQuery::queryPolygons(const dtReal * center,const dtReal * extents,const dtQueryFilter * filter,dtPolyRef * polys,int * polyCount,const int maxPolys) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485196)

Комментарий исходника

```
Finds polygons that overlap the search box.
@param[in]		center		The center of the search box. [(x, y, z)]
@param[in]		extents		The search distance along each axis. [(x, y, z)]
@param[in]		filter		The polygon filter to apply to the query.
@param[out]	polys		The reference ids of the polygons that overlap the query box.
@param[out]	polyCount	The number of polygons in the search result.
@param[in]		maxPolys	The maximum number of polygons the search result can hold.
@returns The status flags for the query.
```

<a id="sym-1486146"></a>

## dtNavMeshQuery::findLocalNeighbourhood

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 558 · prototype

```
dtStatus dtNavMeshQuery::findLocalNeighbourhood(dtPolyRef startRef,const dtReal * centerPos,const dtReal radius,const dtQueryFilter * filter,dtPolyRef * resultRef,dtPolyRef * resultParent,int * resultCount,const int maxResult) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485216)

Комментарий исходника

```
Finds the non-overlapping navigation polygons in the local neighbourhood around the center position.
@param[in]		startRef		The reference id of the polygon where the search starts.
@param[in]		centerPos		The center of the query circle. [(x, y, z)]
@param[in]		radius			The radius of the query circle.
@param[in]		filter			The polygon filter to apply to the query.
@param[out]	resultRef		The reference ids of the polygons touched by the circle.
@param[out]	resultParent	The reference ids of the parent polygons for each result.
Zero if a result polygon has no parent. [opt]
@param[out]	resultCount		The number of polygons found.
@param[in]		maxResult		The maximum number of polygons the result arrays can hold.
@returns The status flags for the query.
```

<a id="sym-1486147"></a>

## dtNavMeshQuery::findWallsInNeighbourhood

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 564 · prototype

```
dtStatus dtNavMeshQuery::findWallsInNeighbourhood(dtPolyRef startRef,const dtReal * centerPos,const dtReal radius,const dtQueryFilter * filter,dtPolyRef * neiRefs,int * neiCount,const int maxNei,dtReal * resultWalls,dtPolyRef * resultRefs,int * resultCount,const int maxResult) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485221)

Комментарий исходника

```
[UE] Finds the wall segments in local neighbourhood
```

<a id="sym-1486148"></a>

## dtNavMeshQuery::findWallsOverlappingShape

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 571 · prototype

```
dtStatus dtNavMeshQuery::findWallsOverlappingShape(dtPolyRef startRef,const dtReal * verts,const int nverts,const dtQueryFilter * filter,dtPolyRef * neiRefs,int * neiCount,const int maxNei,dtReal * resultWalls,dtPolyRef * resultRefs,int * resultCount,const int maxResult) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485222)

Комментарий исходника

```
[UE] Finds the wall segments that overlap the polygon shape.
```

<a id="sym-1486149"></a>

## dtNavMeshQuery::findWallsAroundPath

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 577 · prototype

```
dtStatus dtNavMeshQuery::findWallsAroundPath(const dtPolyRef * path,const int pathCount,const dtReal * searchAreaPoly,const int searchAreaPolyCount,const dtReal maxAreaEnterCost,const dtQueryFilter * filter,dtPolyRef * neiRefs,int * neiCount,const int maxNei,dtReal * resultWalls,dtPolyRef * resultRefs,int * resultCount,const int maxResult) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485223)

Комментарий исходника

```
[UE] Finds the wall segments that overlap the polygon shape.
```

<a id="sym-1486150"></a>

## dtNavMeshQuery::moveAlongSurface

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 592 · prototype

```
dtStatus dtNavMeshQuery::moveAlongSurface(dtPolyRef startRef,const dtReal * startPos,const dtReal * endPos,const dtQueryFilter * filter,dtReal * resultPos,dtPolyRef * visited,int * visitedCount,const int maxVisitedSize) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485206)

Комментарий исходника

```
Moves from the start to the end position constrained to the navigation mesh.
@param[in]		startRef		The reference id of the start polygon.
@param[in]		startPos		A position of the mover within the start polygon. [(x, y, x)]
@param[in]		endPos			The desired end position of the mover. [(x, y, z)]
@param[in]		filter			The polygon filter to apply to the query.
@param[out]	resultPos		The result position of the mover. [(x, y, z)]
@param[out]	visited			The reference ids of the polygons visited during the move.
@param[out]	visitedCount	The number of polygons visited during the move.
@param[in]		maxVisitedSize	The maximum number of polygons the @p visited array can hold.
@returns The status flags for the query.
```

<a id="sym-1486151"></a>

## dtNavMeshQuery::raycast

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 610 · prototype

```
dtStatus dtNavMeshQuery::raycast(dtPolyRef startRef,const dtReal * startPos,const dtReal * endPos,const dtQueryFilter * filter,dtReal * t,dtReal * hitNormal,dtPolyRef * path,int * pathCount,const int maxPath) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485211)

Комментарий исходника

```
Casts a 'walkability' ray along the surface of the navigation mesh from
the start position toward the end position.
@param[in]		startRef	The reference id of the start polygon.
@param[in]		startPos	A position within the start polygon representing
the start of the ray. [(x, y, z)]
@param[in]		endPos		The position to cast the ray toward. [(x, y, z)]
@param[out]	t			The hit parameter. (DT_REAL_MAX if no wall hit.)
@param[out]	hitNormal	The normal of the nearest wall hit. [(x, y, z)]
@param[in]		filter		The polygon filter to apply to the query.
@param[out]	path		The reference ids of the visited polygons. [opt]
@param[out]	pathCount	The number of visited polygons. [opt]
@param[in]		maxPath		The maximum number of polygons the @p path array can hold.
@param[in]		walkableArea Specific area that can be visited or 255 to skip it and test all areas.
@returns The status flags for the query.
```

<a id="sym-1486152"></a>

## dtNavMeshQuery::findDistanceToWall

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 624 · prototype

```
dtStatus dtNavMeshQuery::findDistanceToWall(dtPolyRef startRef,const dtReal * centerPos,const dtReal maxRadius,const dtQueryFilter * filter,dtReal * hitDist,dtReal * hitPos,dtReal * hitNormal) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485224)

Комментарий исходника

```
Finds the distance from the specified position to the nearest polygon wall.
@param[in]		startRef		The reference id of the polygon containing @p centerPos.
@param[in]		centerPos		The center of the search circle. [(x, y, z)]
@param[in]		maxRadius		The radius of the search circle.
@param[in]		filter			The polygon filter to apply to the query.
@param[out]	hitDist			The distance to the nearest wall from @p centerPos.
@param[out]	hitPos			The nearest position on the wall that was hit. [(x, y, z)]
@param[out]	hitNormal		The normalized ray formed from the wall point to the
source point. [(x, y, z)]
@returns The status flags for the query.
```

<a id="sym-1486153"></a>

## dtNavMeshQuery::getPolyWallSegments

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 637 · prototype

```
dtStatus dtNavMeshQuery::getPolyWallSegments(dtPolyRef ref,const dtQueryFilter * filter,dtReal * segmentVerts,dtPolyRef * segmentRefs,int * segmentCount,const int maxSegments) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485218)

Комментарий исходника

```
Returns the segments for the specified polygon, optionally including portals.
@param[in]		ref				The reference id of the polygon.
@param[in]		filter			The polygon filter to apply to the query.
@param[out]	segmentVerts	The segments. [(ax, ay, az, bx, by, bz) * segmentCount]
@param[out]	segmentRefs		The reference ids of each segment's neighbor polygon.
Or zero if the segment is a wall. [opt] [(parentRef) * @p segmentCount]
@param[out]	segmentCount	The number of segments returned.
@param[in]		maxSegments		The maximum number of segments the result arrays can hold.
@returns The status flags for the query.
```

<a id="sym-1486154"></a>

## dtNavMeshQuery::findRandomPoint

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 648 · prototype

```
dtStatus dtNavMeshQuery::findRandomPoint(const dtQueryFilter * filter,float (* frand)(),dtPolyRef * randomRef,dtReal * randomPt) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485178)

Комментарий исходника

```
Returns random location on navmesh.
Polygons are chosen weighted by area. The search runs in linear related to number of polygon.
@param[in]		filter			The polygon filter to apply to the query.
@param[in]		frand			Function returning a random number [0..1).
@param[out]	randomRef		The reference id of the random location.
@param[out]	randomPt		The random location.
@returns The status flags for the query.
```

<a id="sym-1486155"></a>

## dtNavMeshQuery::findRandomPointAroundCircle

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 661 · prototype

```
dtStatus dtNavMeshQuery::findRandomPointAroundCircle(dtPolyRef startRef,const dtReal * centerPos,const dtReal maxRadius,const dtQueryFilter * filter,float (* frand)(),dtPolyRef * randomRef,dtReal * randomPt) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485179)

Комментарий исходника

```
Returns random location on navmesh within the reach of specified location.
Polygons are chosen weighted by area. The search runs in linear related to number of polygon.
The location is not exactly constrained by the circle, but it limits the visited polygons.
@param[in]		startRef		The reference id of the polygon where the search starts.
@param[in]		centerPos		The center of the search circle. [(x, y, z)]
@param[in]		filter			The polygon filter to apply to the query.
@param[in]		frand			Function returning a random number [0..1).
@param[out]	randomRef		The reference id of the random location.
@param[out]	randomPt		The random location. [(x, y, z)]
@returns The status flags for the query.
```

<a id="sym-1486156"></a>

## dtNavMeshQuery::findRandomPointInPoly

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 670 · prototype

```
dtStatus dtNavMeshQuery::findRandomPointInPoly(dtPolyRef ref,float (* frand)(),dtReal * randomPt) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485180)

Комментарий исходника

```
Returns random location inside the specified polygon.
@param[in]		ref				The reference id of the polygon.
@param[in]		frand			Function returning a random number [0..1).
@param[out]	randomPt		The random location. [(x, y, z)]
@returns The status flags for the query.
```

<a id="sym-1486157"></a>

## dtNavMeshQuery::testClusterPath

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 678 · prototype

```
dtStatus dtNavMeshQuery::testClusterPath(dtPolyRef startRef,dtPolyRef endRef) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485198)

Комментарий исходника

```
Check if there is a path from start polygon to the end polygon using cluster graph
(cheap, does not care about link costs)
@param[in]		startRef			The reference id of the start polygon.
@param[in]		endRef				The reference id of the end polygon.
```

<a id="sym-1486158"></a>

## dtNavMeshQuery::findRandomPointInCluster

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 685 · prototype

```
dtStatus dtNavMeshQuery::findRandomPointInCluster(dtClusterRef clusterRef,float (* frand)(),dtPolyRef * randomRef,dtReal * randomPt) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485181)

Комментарий исходника

```
Returns random location on navmesh within specified cluster.
@param[in]		frand			Function returning a random number [0..1).
@param[out]	randomRef		The reference id of the random location.
@param[out]	randomPt		The random location.
@returns The status flags for the query.
```

<a id="sym-1486159"></a>

## dtNavMeshQuery::getPolyCluster

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 692 · prototype

```
dtStatus dtNavMeshQuery::getPolyCluster(dtPolyRef polyRef,dtClusterRef & clusterRef) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485190)

Комментарий исходника

```
Gets the cluster containing given polygon
@param[in]		polyRef		The reference id of the polygon.
@param[out]	clusterRef	The reference id of the cluster
@returns The status flags for the query.
```

<a id="sym-1486160"></a>

## dtNavMeshQuery::closestPointOnPoly

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 701 · prototype

```
dtStatus dtNavMeshQuery::closestPointOnPoly(dtPolyRef ref,const dtReal * pos,dtReal * closest) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485182)

Комментарий исходника

```
Finds the closest point on the specified polygon.
@param[in]		ref			The reference id of the polygon.
@param[in]		pos			The position to check. [(x, y, z)]
@param[out]	closest		The closest point on the polygon. [(x, y, z)]
@returns The status flags for the query.
```

<a id="sym-1486161"></a>

## dtNavMeshQuery::closestPointOnPolyBoundary

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 709 · prototype

```
dtStatus dtNavMeshQuery::closestPointOnPolyBoundary(dtPolyRef ref,const dtReal * pos,dtReal * closest) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485184)

Комментарий исходника

```
Returns a point on the boundary closest to the source point if the source point is outside the
polygon's xz-bounds.
@param[in]		ref			The reference id to the polygon.
@param[in]		pos			The position to check. [(x, y, z)]
@param[out]	closest		The closest point. [(x, y, z)]
@returns The status flags for the query.
```

<a id="sym-1486162"></a>

## dtNavMeshQuery::projectedPointOnPoly

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 716 · prototype

```
dtStatus dtNavMeshQuery::projectedPointOnPoly(dtPolyRef ref,const dtReal * pos,dtReal * projected) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485185)

Комментарий исходника

```
Finds the point's projection on the specified polygon.
@param[in]		ref			The reference id of the polygon.
@param[in]		pos			The position to check. [(x, y, z)]
@param[out]	closest		The projected point on the polygon. [(x, y, z)]
@returns The status flags for the query.
```

<a id="sym-1486163"></a>

## dtNavMeshQuery::isPointInsidePoly

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 723 · prototype

```
dtStatus dtNavMeshQuery::isPointInsidePoly(dtPolyRef ref,const dtReal * pos,bool & result) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485186)

Комментарий исходника

```
Checks if specified pos is inside given polygon specified by ref
@param[in]		ref			The reference id of the polygon.
@param[in]		pos			The position to check. [(x, y, z)]
@param[out]	result		The result of the check, whether the point is inside (true) or not (false)
@returns The status flags for the query.
```

<a id="sym-1486164"></a>

## dtNavMeshQuery::getPolyHeight

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 730 · prototype

```
dtStatus dtNavMeshQuery::getPolyHeight(dtPolyRef ref,const dtReal * pos,dtReal * height) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485189)

Комментарий исходника

```
Gets the height of the polygon at the provided position using the height detail. (Most accurate.)
@param[in]		ref			The reference id of the polygon.
@param[in]		pos			A position within the xz-bounds of the polygon. [(x, y, z)]
@param[out]	height		The height at the surface of the polygon.
@returns The status flags for the query.
```

<a id="sym-1486165"></a>

## dtNavMeshQuery::isValidPolyRef

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 739 · prototype

```
bool dtNavMeshQuery::isValidPolyRef(dtPolyRef ref,const dtQueryFilter * filter) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485225)

Комментарий исходника

```
Returns true if the polygon reference is valid and passes the filter restrictions.
@param[in]		ref			The polygon reference to check.
@param[in]		filter		The filter to apply.
```

<a id="sym-1486166"></a>

## dtNavMeshQuery::isInClosedList

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 744 · prototype

```
bool dtNavMeshQuery::isInClosedList(dtPolyRef ref) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485226)

Комментарий исходника

```
Returns true if the polygon reference is in the closed list.
@param[in]		ref		The reference id of the polygon to check.
@returns True if the polygon is in closed list.
```

<a id="sym-1486167"></a>

## dtNavMeshQuery::wasClusterLinkSearched

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 750 · prototype

```
bool dtNavMeshQuery::wasClusterLinkSearched(dtPolyRef cFrom,dtPolyRef cTo) const
```

Комментарий исходника

```
Returns true if the cluster link was used in previous search.
@param[in]		cFrom		The reference id of the start cluster.
@param[in]		cto			The reference id of the end cluster.
@returns True if the cluster link was searched.
```

<a id="sym-1486168"></a>

## dtNavMeshQuery::getNodePool

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 754 · function

```
class:dtNodePool * dtNavMeshQuery::getNodePool() const
```

AST · строки 754–754

```
754 Возвращает m_nodePool
```

<a id="sym-1486169"></a>

## dtNavMeshQuery::getAttachedNavMesh

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 758 · function

```
const dtNavMesh * dtNavMeshQuery::getAttachedNavMesh() const
```

AST · строки 758–758

```
758 Возвращает m_nav
```

<a id="sym-1486170"></a>

## dtNavMeshQuery::getCurrentBestResult

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 761 · function

```
void dtNavMeshQuery::getCurrentBestResult(struct dtNode * & bestNode,dtReal & bestCost) const
```

AST · строки 761–761

```
761 Записывает в bestNode значение m_query.lastBestNode
761 Записывает в bestCost значение m_query.lastBestNodeCost
```

<a id="sym-1486171"></a>

## dtNavMeshQuery::getQueryNodes

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 763 · function

```
int dtNavMeshQuery::getQueryNodes() const
```

AST · строки 763–763

```
763 Возвращает m_queryNodes
```

<a id="sym-1486172"></a>

## dtNavMeshQuery::getNeighbourTileAt

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 769 · prototype

```
dtMeshTile * dtNavMeshQuery::getNeighbourTileAt(int x,int y,int side) const
```

Комментарий исходника

```
Returns neighbour tile based on side.
```

<a id="sym-1486173"></a>

## dtNavMeshQuery::queryPolygonsInTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 772 · prototype

```
int dtNavMeshQuery::queryPolygonsInTile(const dtMeshTile * tile,const dtReal * qmin,const dtReal * qmax,const dtQueryFilter * filter,dtPolyRef * polys,const int maxPolys) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485195)

Комментарий исходника

```
Queries polygons within a tile.
```

<a id="sym-1486174"></a>

## dtNavMeshQuery::findNearestPolyInTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 775 · prototype

```
dtPolyRef dtNavMeshQuery::findNearestPolyInTile(const dtMeshTile * tile,const dtReal * center,const dtReal * extents,const dtQueryFilter * filter,dtReal * nearestPt) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485194)

Комментарий исходника

```
Find nearest polygon within a tile.
```

<a id="sym-1486175"></a>

## dtNavMeshQuery::closestPointOnPolyInTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 778 · prototype

```
void dtNavMeshQuery::closestPointOnPolyInTile(const dtMeshTile * tile,const dtPoly * poly,const dtReal * pos,dtReal * closest) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485183)

Комментарий исходника

```
Returns closest point on polygon.
```

<a id="sym-1486176"></a>

## dtNavMeshQuery::projectedPointOnPolyInTile

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 781 · prototype

```
dtStatus dtNavMeshQuery::projectedPointOnPolyInTile(const dtMeshTile * tile,const dtPoly * poly,const dtReal * pos,dtReal * projected) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485187)

Комментарий исходника

```
Returns projected point on polygon.
```

<a id="sym-1486177"></a>

## dtNavMeshQuery::dtApplyEpsilon

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 785 · prototype

```
void dtNavMeshQuery::dtApplyEpsilon(dtReal * extents)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485188)

Комментарий исходника

```
@UE BEGIN
Handle 0 extents by having the vector components set to a minimum value.
```

<a id="sym-1486178"></a>

## dtNavMeshQuery::getPortalPoints

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 790 · prototype

```
dtStatus dtNavMeshQuery::getPortalPoints(dtPolyRef from,dtPolyRef to,dtReal * left,dtReal * right,unsigned char & fromType,unsigned char & toType) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485207)

Комментарий исходника

```
Returns portal points between two polygons.
```

<a id="sym-1486179"></a>

## dtNavMeshQuery::getPortalPoints

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 792 · prototype

```
dtStatus dtNavMeshQuery::getPortalPoints(dtPolyRef from,const dtPoly * fromPoly,const dtMeshTile * fromTile,dtPolyRef to,const dtPoly * toPoly,const dtMeshTile * toTile,dtReal * left,dtReal * right) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485208)

<a id="sym-1486180"></a>

## dtNavMeshQuery::getEdgeMidPoint

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 797 · prototype

```
dtStatus dtNavMeshQuery::getEdgeMidPoint(dtPolyRef from,dtPolyRef to,dtReal * mid) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485209)

Комментарий исходника

```
Returns edge mid point between two polygons.
```

<a id="sym-1486181"></a>

## dtNavMeshQuery::getEdgeMidPoint

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 798 · prototype

```
dtStatus dtNavMeshQuery::getEdgeMidPoint(dtPolyRef from,const dtPoly * fromPoly,const dtMeshTile * fromTile,dtPolyRef to,const dtPoly * toPoly,const dtMeshTile * toTile,dtReal * mid) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485210)

<a id="sym-1486182"></a>

## dtNavMeshQuery::appendVertex

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 804 · prototype

```
dtStatus dtNavMeshQuery::appendVertex(const dtReal * pos,const unsigned char flags,const dtPolyRef ref,dtQueryResult & result,const bool bOverrideIdenticalPosition=true) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485203)

Комментарий исходника

```
Appends vertex to a straight path
```

<a id="sym-1486183"></a>

## dtNavMeshQuery::appendPortals

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 808 · prototype

```
dtStatus dtNavMeshQuery::appendPortals(const int startIdx,const int endIdx,const dtReal * endPos,const dtPolyRef * path,dtQueryResult & result,const int options) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485204)

Комментарий исходника

```
Appends intermediate portal points to a straight path.
```

<a id="sym-1486184"></a>

## dtNavMeshQuery::passLinkFilterByRef

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 811 · function

```
bool dtNavMeshQuery::passLinkFilterByRef(const dtMeshTile * tile,const dtPolyRef ref) const
```

AST · строки 811–814

```
813 Возвращает passLinkFilter(tile, m_nav->decodePolyIdPoly(ref))
```

<a id="sym-1486185"></a>

## dtNavMeshQuery::passLinkFilter

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 816 · function

```
bool dtNavMeshQuery::passLinkFilter(const dtMeshTile * tile,const int polyIdx) const
```

AST · строки 816–824

```
818 Объявляет — const int linkIdx = polyIdx - tile->header->offMeshBase;
820 Возвращает !(m_linkFilter && polyIdx >= tile->header->offMeshBase && linkIdx < tile->header->offMeshConCount && tile->offMeshCons[linkIdx].userId != 0 && m_linkFilter->isLinkAllowed(tile->offMeshCons[linkIdx].userId) == false)
```

<a id="sym-1486186"></a>

## dtNavMeshQuery::setRequireNavigableEndLocation

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 827 · function

```
void dtNavMeshQuery::setRequireNavigableEndLocation(const bool value)
```

Выполняет присваивание m_query.requireNavigableEndLocation из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 827–827

```
827 Записывает в m_query.requireNavigableEndLocation значение value
```

<a id="sym-1486187"></a>

## dtNavMeshQuery::isRequiringNavigableEndLocation

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 828 · function

```
bool dtNavMeshQuery::isRequiringNavigableEndLocation() const
```

AST · строки 828–828

```
828 Возвращает m_query.requireNavigableEndLocation
```

<a id="sym-1486188"></a>

## dtAllocNavMeshQuery

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 858 · prototype

```
dtNavMeshQuery * dtAllocNavMeshQuery()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485164)

Комментарий исходника

```
Allocates a query object using the Detour allocator.
@return An allocated query object, or null on failure.
@ingroup detour
```

<a id="sym-1486189"></a>

## dtFreeNavMeshQuery

Source/Runtime/Navmesh/Public/Detour/DetourNavMeshQuery.h, строка 863 · prototype

```
void dtFreeNavMeshQuery(dtNavMeshQuery * query)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485165)

Комментарий исходника

```
Frees the specified query object using the Detour allocator.
@param[in]		query		A query object allocated using #dtAllocNavMeshQuery
@ingroup detour
```

<a id="sym-1486190"></a>

## dtNodePool::dtNodePool

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 52 · prototype

```
dtNodePool::dtNodePool(int maxNodes,int hashSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485229)

<a id="sym-1486191"></a>

## dtNodePool::~dtNodePool

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 53 · prototype

```
dtNodePool::~dtNodePool()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485230)

<a id="sym-1486192"></a>

## dtNodePool::operator =

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 54 · function

```
void dtNodePool::operator =(const dtNodePool &)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1486193"></a>

## dtNodePool::clear

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 55 · prototype

```
void dtNodePool::clear()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485231)

<a id="sym-1486194"></a>

## dtNodePool::getNode

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 56 · prototype

```
dtNode * dtNodePool::getNode(dtPolyRef id)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485233)

<a id="sym-1486195"></a>

## dtNodePool::findNode

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 57 · prototype

```
dtNode * dtNodePool::findNode(dtPolyRef id)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485232)

<a id="sym-1486196"></a>

## dtNodePool::getNodeIdx

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 59 · function

```
unsigned int dtNodePool::getNodeIdx(const dtNode * node) const
```

AST · строки 59–63

```
61 Если (!node)
61   Возвращает 0
62 Возвращает (unsigned int)(node - m_nodes)+1
```

<a id="sym-1486197"></a>

## dtNodePool::getNodeAtIdx

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 65 · function

```
dtNode * dtNodePool::getNodeAtIdx(unsigned int idx)
```

AST · строки 65–69

```
67 Если (!idx)
67   Возвращает 0
68 Возвращает &m_nodes[idx-1]
```

<a id="sym-1486198"></a>

## dtNodePool::getNodeAtIdx

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 71 · function

```
const dtNode * dtNodePool::getNodeAtIdx(unsigned int idx) const
```

AST · строки 71–75

```
73 Если (!idx)
73   Возвращает 0
74 Возвращает &m_nodes[idx-1]
```

<a id="sym-1486199"></a>

## dtNodePool::getMemUsed

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 77 · function

```
int dtNodePool::getMemUsed() const
```

AST · строки 77–83

```
79 Возвращает sizeof(*this) + sizeof(dtNode)*m_maxNodes + sizeof(dtNodeIndex)*m_maxNodes + sizeof(dtNodeIndex)*m_hashSize
```

<a id="sym-1486200"></a>

## dtNodePool::getMaxNodes

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 85 · function

```
int dtNodePool::getMaxNodes() const
```

AST · строки 85–85

```
85 Возвращает m_maxNodes
```

<a id="sym-1486201"></a>

## dtNodePool::getMaxRuntimeNodes

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 90 · function

```
int dtNodePool::getMaxRuntimeNodes() const
```

AST · строки 90–90

```
90 Возвращает m_maxRuntimeNodes
```

<a id="sym-1486202"></a>

## dtNodePool::getNodeCount

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 92 · function

```
int dtNodePool::getNodeCount() const
```

AST · строки 92–92

```
92 Возвращает m_nodeCount
```

<a id="sym-1486203"></a>

## dtNodePool::getHashSize

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 94 · function

```
int dtNodePool::getHashSize() const
```

AST · строки 94–94

```
94 Возвращает m_hashSize
```

<a id="sym-1486204"></a>

## dtNodePool::getFirst

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 95 · function

```
dtNodeIndex dtNodePool::getFirst(int bucket) const
```

Возвращает результат индексирования m_first значением bucket. Проверка допустимости индекса внутри оператора [] зависит от типа m_first.

AST · строки 95–95

```
95 Возвращает m_first[bucket]
```

<a id="sym-1486205"></a>

## dtNodePool::getNext

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 96 · function

```
dtNodeIndex dtNodePool::getNext(int i) const
```

Возвращает результат индексирования m_next значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_next.

AST · строки 96–96

```
96 Возвращает m_next[i]
```

<a id="sym-1486206"></a>

## dtNodePool::setMaxRuntimeNodes

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 100 · function

```
void dtNodePool::setMaxRuntimeNodes(const int newMaxRuntimeNodes)
```

Выполняет присваивание m_maxRuntimeNodes из newMaxRuntimeNodes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в m_maxRuntimeNodes значение newMaxRuntimeNodes
```

<a id="sym-1486207"></a>

## dtNodeQueue::dtNodeQueue

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 119 · prototype

```
dtNodeQueue::dtNodeQueue(int n)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485234)

<a id="sym-1486208"></a>

## dtNodeQueue::~dtNodeQueue

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 120 · prototype

```
dtNodeQueue::~dtNodeQueue()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485235)

<a id="sym-1486209"></a>

## dtNodeQueue::operator =

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 121 · function

```
void dtNodeQueue::operator =(dtNodeQueue &)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1486210"></a>

## dtNodeQueue::clear

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 123 · function

```
void dtNodeQueue::clear()
```

Выполняет присваивание m_size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в m_size значение 0
```

<a id="sym-1486211"></a>

## dtNodeQueue::top

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 128 · function

```
dtNode * dtNodeQueue::top()
```

Возвращает результат индексирования m_heap значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_heap.

AST · строки 128–131

```
130 Возвращает m_heap[0]
```

<a id="sym-1486212"></a>

## dtNodeQueue::pop

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 133 · function

```
dtNode * dtNodeQueue::pop()
```

AST · строки 133–139

```
135 Объявляет — dtNode* result = m_heap[0];
136 Операция — m_size--
137 Вызывает trickleDown(0, m_heap[m_size])
138 Возвращает result
```

<a id="sym-1486213"></a>

## dtNodeQueue::push

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 141 · function

```
void dtNodeQueue::push(dtNode * node)
```

AST · строки 141–145

```
143 Операция — m_size++
144 Вызывает bubbleUp(m_size-1, node)
```

<a id="sym-1486214"></a>

## dtNodeQueue::modify

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 147 · function

```
void dtNodeQueue::modify(dtNode * node)
```

AST · строки 147–157

```
149 Цикл — for (int i = 0; i < m_size; ++i)
151   Если (m_heap[i] == node)
153     Вызывает bubbleUp(i, node)
154     Завершает вызов без значения
```

<a id="sym-1486215"></a>

## dtNodeQueue::empty

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 159 · function

```
bool dtNodeQueue::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 159–159

```
159 Возвращает m_size == 0
```

<a id="sym-1486216"></a>

## dtNodeQueue::getMemUsed

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 161 · function

```
int dtNodeQueue::getMemUsed() const
```

AST · строки 161–165

```
163 Возвращает sizeof(*this) + sizeof(dtNode*)*(m_capacity+1)
```

<a id="sym-1486217"></a>

## dtNodeQueue::getCapacity

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 167 · function

```
int dtNodeQueue::getCapacity() const
```

AST · строки 167–167

```
167 Возвращает m_capacity
```

<a id="sym-1486218"></a>

## dtNodeQueue::bubbleUp

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 170 · prototype

```
void dtNodeQueue::bubbleUp(int i,dtNode * node)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485236)

<a id="sym-1486219"></a>

## dtNodeQueue::trickleDown

Source/Runtime/Navmesh/Public/Detour/DetourNode.h, строка 171 · prototype

```
void dtNodeQueue::trickleDown(int i,dtNode * node)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485237)

<a id="sym-1486220"></a>

## dtStatusSucceed

Source/Runtime/Navmesh/Public/Detour/DetourStatus.h, строка 47 · function

```
bool dtStatusSucceed(dtStatus status)
```

AST · строки 47–50

```
49 Возвращает (status & DT_SUCCESS) != 0
```

<a id="sym-1486221"></a>

## dtStatusFailed

Source/Runtime/Navmesh/Public/Detour/DetourStatus.h, строка 53 · function

```
bool dtStatusFailed(dtStatus status)
```

AST · строки 53–56

```
55 Возвращает (status & DT_FAILURE) != 0
```

<a id="sym-1486222"></a>

## dtStatusInProgress

Source/Runtime/Navmesh/Public/Detour/DetourStatus.h, строка 59 · function

```
bool dtStatusInProgress(dtStatus status)
```

AST · строки 59–62

```
61 Возвращает (status & DT_IN_PROGRESS) != 0
```

<a id="sym-1486223"></a>

## dtStatusDetail

Source/Runtime/Navmesh/Public/Detour/DetourStatus.h, строка 65 · function

```
bool dtStatusDetail(dtStatus status,unsigned int detail)
```

AST · строки 65–68

```
67 Возвращает (status & detail) != 0
```

<a id="sym-1486224"></a>

## dtCrowd::updateTopologyOptimization

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 281 · prototype

```
void dtCrowd::updateTopologyOptimization(dtCrowdAgent ** agents,const int nagents,const dtReal dt)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485276)

<a id="sym-1486225"></a>

## dtCrowd::updateMoveRequest

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 282 · prototype

```
void dtCrowd::updateMoveRequest(const dtReal dt)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485275)

<a id="sym-1486226"></a>

## dtCrowd::checkPathValidity

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 283 · prototype

```
void dtCrowd::checkPathValidity(dtCrowdAgent ** agents,const int nagents,const dtReal dt)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485277)

<a id="sym-1486227"></a>

## dtCrowd::requestMoveTargetReplan

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 285 · prototype

```
bool dtCrowd::requestMoveTargetReplan(const int idx,dtPolyRef ref,const dtReal * pos)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485266)

<a id="sym-1486228"></a>

## dtCrowd::purge

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 287 · prototype

```
void dtCrowd::purge()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485252)

<a id="sym-1486229"></a>

## dtCrowd::dtCrowd

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 290 · prototype

```
dtCrowd::dtCrowd()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485250)

<a id="sym-1486230"></a>

## dtCrowd::~dtCrowd

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 291 · prototype

```
dtCrowd::~dtCrowd()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485251)

<a id="sym-1486231"></a>

## dtCrowd::init

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 298 · prototype

```
bool dtCrowd::init(const int maxAgents,const dtReal maxAgentRadius,dtNavMesh * nav)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485253)

Комментарий исходника

```
Initializes the crowd.
@param[in]		maxAgents		The maximum number of agents the crowd can manage. [Limit: >= 1]
@param[in]		maxAgentRadius	The maximum radius of any agent that will be added to the crowd. [Limit: > 0]
@param[in]		nav				The navigation mesh to use for planning.
@return True if the initialization succeeded.
```

<a id="sym-1486232"></a>

## dtCrowd::initAvoidance

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 305 · prototype

```
bool dtCrowd::initAvoidance(const int maxNeighbors,const int maxWalls,const int maxCustomPatterns)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485254)

Комментарий исходника

```
[UE] Initializes the avoidance query.
@param[in]		maxNeighbors		The maximum number of processed neighbors
@param[in]		maxWalls			The maximum number of processed wall segments
@param[in]		maxCustomPatterns	The maximum number of custom sampling patterns
@return True if the initialization succeeded.
```

<a id="sym-1486233"></a>

## dtCrowd::setObstacleAvoidanceParams

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 310 · prototype

```
void dtCrowd::setObstacleAvoidanceParams(const int idx,const dtObstacleAvoidanceParams * params)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485255)

Комментарий исходника

```
Sets the shared avoidance configuration for the specified index.
@param[in]		idx		The index. [Limits: 0 <= value < #DT_CROWD_MAX_OBSTAVOIDANCE_PARAMS]
@param[in]		params	The new configuration.
```

<a id="sym-1486234"></a>

## dtCrowd::getObstacleAvoidanceParams

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 316 · prototype

```
const dtObstacleAvoidanceParams * dtCrowd::getObstacleAvoidanceParams(const int idx) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485256)

Комментарий исходника

```
Gets the shared avoidance configuration for the specified index.
@param[in]		idx		The index of the configuration to retreive.
[Limits:  0 <= value < #DT_CROWD_MAX_OBSTAVOIDANCE_PARAMS]
@return The requested configuration.
```

<a id="sym-1486235"></a>

## dtCrowd::setObstacleAvoidancePattern

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 323 · prototype

```
void dtCrowd::setObstacleAvoidancePattern(int idx,const dtReal * angles,const dtReal * radii,int nsamples)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485257)

Комментарий исходника

```
[UE] Sets the shared avoidance sampling pattern for the specified index.
@param[in]		idx			The index.
@param[in]		angles		radians from direction of desired velocity [Count: nsamples]
@param[in]		radii		normalized radii (0..1) for each sample [Count: nsamples]
@param[in]		nsamples	The number of samples
```

<a id="sym-1486236"></a>

## dtCrowd::getObstacleAvoidancePattern

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 331 · prototype

```
bool dtCrowd::getObstacleAvoidancePattern(int idx,dtReal * angles,dtReal * radii,int * nsamples)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485258)

Комментарий исходника

```
[UE] Gets the shared avoidance sampling pattern for the specified index.
@param[in]		idx			The index.
@param[in]		angles		radians from direction of desired velocity [Count: nsamples]
@param[in]		radii		normalized radii (0..1) for each sample [Count: nsamples]
@param[in]		nsamples	The number of samples
@return true if pattern was found
```

<a id="sym-1486237"></a>

## dtCrowd::getAgent

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 336 · prototype

```
const dtCrowdAgent * dtCrowd::getAgent(const int idx)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485260)

Комментарий исходника

```
Gets the specified agent from the pool.
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
@return The requested agent.
```

<a id="sym-1486238"></a>

## dtCrowd::getAgentCount

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 340 · prototype

```
const int dtCrowd::getAgentCount() const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485259)

Комментарий исходника

```
The maximum number of agents that can be managed by the object.
@return The maximum number of agents.
```

<a id="sym-1486239"></a>

## dtCrowd::addAgent

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 347 · prototype

```
int dtCrowd::addAgent(const dtReal * pos,const dtCrowdAgentParams & params,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485263)

Комментарий исходника

```
Adds a new agent to the crowd.
@param[in]		pos		The requested position of the agent. [(x, y, z)]
@param[in]		params	The configutation of the agent.
@param[in]		filter	[UE] query filter used by agent
@return The index of the agent in the agent pool. Or -1 if the agent could not be added.
```

<a id="sym-1486240"></a>

## dtCrowd::updateAgentParameters

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 352 · prototype

```
void dtCrowd::updateAgentParameters(const int idx,const dtCrowdAgentParams & params)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485261)

Комментарий исходника

```
Updates the specified agent's configuration.
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
@param[in]		params	The new agent configuration.
```

<a id="sym-1486241"></a>

## dtCrowd::updateAgentFilter

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 358 · prototype

```
bool dtCrowd::updateAgentFilter(const int idx,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485262)

Комментарий исходника

```
[UE] Updates the specified agent's query filter.
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
@param[in]		filter	The new filter.
@return True if the request was successfully submitted.
```

<a id="sym-1486242"></a>

## dtCrowd::updateAgentState

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 363 · prototype

```
void dtCrowd::updateAgentState(const int idx,bool repath)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485264)

Комментарий исходника

```
[UE] Refresh state of agent, used after completing movement through offmesh links
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
@param[in]		repath	If set, agent will invalidate its path
```

<a id="sym-1486243"></a>

## dtCrowd::removeAgent

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 367 · prototype

```
void dtCrowd::removeAgent(const int idx)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485265)

Комментарий исходника

```
Removes the agent from the crowd.
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
```

<a id="sym-1486244"></a>

## dtCrowd::requestMoveTarget

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 374 · prototype

```
bool dtCrowd::requestMoveTarget(const int idx,dtPolyRef ref,const dtReal * pos)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485267)

Комментарий исходника

```
Submits a new move request for the specified agent.
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
@param[in]		ref		The position's polygon reference.
@param[in]		pos		The position within the polygon. [(x, y, z)]
@return True if the request was successfully submitted.
```

<a id="sym-1486245"></a>

## dtCrowd::requestMoveVelocity

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 380 · prototype

```
bool dtCrowd::requestMoveVelocity(const int idx,const dtReal * vel)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485268)

Комментарий исходника

```
Submits a new move request for the specified agent.
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
@param[in]		vel		The movement velocity. [(x, y, z)]
@return True if the request was successfully submitted.
```

<a id="sym-1486246"></a>

## dtCrowd::resetMoveTarget

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 385 · prototype

```
bool dtCrowd::resetMoveTarget(const int idx)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485269)

Комментарий исходника

```
Resets any request for the specified agent.
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
@return True if the request was successfully reseted.
```

<a id="sym-1486247"></a>

## dtCrowd::setAgentWaiting

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 389 · prototype

```
bool dtCrowd::setAgentWaiting(const int idx)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485270)

Комментарий исходника

```
[UE] Switch to waiting state
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
```

<a id="sym-1486248"></a>

## dtCrowd::setAgentBackOnLink

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 393 · prototype

```
bool dtCrowd::setAgentBackOnLink(const int idx)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485271)

Комментарий исходника

```
[UE] Switch to offmesh link state
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
```

<a id="sym-1486249"></a>

## dtCrowd::resetAgentVelocity

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 397 · prototype

```
bool dtCrowd::resetAgentVelocity(const int idx)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485272)

Комментарий исходника

```
[UE] Resets agent's velocity
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
```

<a id="sym-1486250"></a>

## dtCrowd::getActiveAgents

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 403 · prototype

```
int dtCrowd::getActiveAgents(dtCrowdAgent ** agents,const int maxAgents)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485273)

Комментарий исходника

```
Gets the active agents int the agent pool.
@param[out]	agents		An array of agent pointers. [(#dtCrowdAgent *) * maxAgents]
@param[in]		maxAgents	The size of the crowd agent array.
@return The number of agents returned in @p agents.
```

<a id="sym-1486251"></a>

## dtCrowd::cacheActiveAgents

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 407 · prototype

```
int dtCrowd::cacheActiveAgents()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485274)

Комментарий исходника

```
Cache list of active agents
@return The number of active agents
```

<a id="sym-1486252"></a>

## dtCrowd::update

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 412 · prototype

```
void dtCrowd::update(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485278)

Комментарий исходника

```
Updates the steering and positions of all agents.
@param[in]		dt		The time, in seconds, to update the simulation. [Limit: > 0]
@param[out]	debug	A debug object to load with debug information. [Opt]
```

<a id="sym-1486253"></a>

## dtCrowd::updateStepPaths

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 417 · prototype

```
void dtCrowd::updateStepPaths(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485279)

Комментарий исходника

```
[UE] Split update into several smaller components: path validity, path cache and path optimizations
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486254"></a>

## dtCrowd::updateStepProximityData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 422 · prototype

```
void dtCrowd::updateStepProximityData(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485280)

Комментарий исходника

```
[UE] Split update into several smaller components: neighbors and boundaries
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486255"></a>

## dtCrowd::updateStepNextMovePoint

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 427 · prototype

```
void dtCrowd::updateStepNextMovePoint(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485281)

Комментарий исходника

```
[UE] Split update into several smaller components: next corner for move, trigger offmesh links
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486256"></a>

## dtCrowd::updateStepSteering

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 432 · prototype

```
void dtCrowd::updateStepSteering(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485282)

Комментарий исходника

```
[UE] Split update into several smaller components: steering
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486257"></a>

## dtCrowd::updateStepAvoidance

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 437 · prototype

```
void dtCrowd::updateStepAvoidance(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485283)

Комментарий исходника

```
[UE] Split update into several smaller components: avoidance
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486258"></a>

## dtCrowd::updateStepMove

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 442 · prototype

```
void dtCrowd::updateStepMove(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485284)

Комментарий исходника

```
[UE] Split update into several smaller components: integrate velocities and handle collisions
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486259"></a>

## dtCrowd::updateStepCorridor

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 447 · prototype

```
void dtCrowd::updateStepCorridor(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485285)

Комментарий исходника

```
[UE] Split update into several smaller components: corridor updates at new position
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486260"></a>

## dtCrowd::updateStepOffMeshAnim

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 452 · prototype

```
void dtCrowd::updateStepOffMeshAnim(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485286)

Комментарий исходника

```
[UE] Split update into several smaller components: offmesh anims
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486261"></a>

## dtCrowd::updateStepOffMeshVelocity

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 457 · prototype

```
void dtCrowd::updateStepOffMeshVelocity(const dtReal dt,dtCrowdAgentDebugInfo * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485287)

Комментарий исходника

```
[UE] Split update into several smaller components: offmesh link velocity (instead of playing animation)
@param[in]		dt		Delta time in seconds
@param[in]		nagents	Number of active agents
```

<a id="sym-1486262"></a>

## dtCrowd::setAgentCheckInterval

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 461 · prototype

```
void dtCrowd::setAgentCheckInterval(const dtReal t)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485288)

Комментарий исходника

```
[UE] Set time between attempts to restore agents state
@param[in]		t		Time in seconds
```

<a id="sym-1486263"></a>

## dtCrowd::setAgentCorridor

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 469 · prototype

```
bool dtCrowd::setAgentCorridor(const int idx,const dtPolyRef * path,const int npath)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485293)

Комментарий исходника

```
[UE] Set agent corridor, works only just after requesting move target
when agent didn't start any pathfinding operations yet
Use with caution!
@param[in]		idx		The agent index. [Limits: 0 <= value < #getAgentCount()]
@param[in]		path	The path corridor. [(polyRef) * @p npolys]
@param[in]		npath	The number of polygons in the path.
```

<a id="sym-1486264"></a>

## dtCrowd::setSingleAreaVisibilityOptimization

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 475 · prototype

```
void dtCrowd::setSingleAreaVisibilityOptimization(bool bEnable)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485289)

Комментарий исходника

```
[UE] Set visibility optimization to use single area raycasts
This will prevent from cutting through polys marked as different area
which could have been avoided in corridor's path
@param[in]		bEnable	New state of single area raycast mode
```

<a id="sym-1486265"></a>

## dtCrowd::setPruneStartedOffmeshConnections

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 480 · prototype

```
void dtCrowd::setPruneStartedOffmeshConnections(bool bRemoveFromCorridor)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485290)

Комментарий исходника

```
[UE] Set offmesh connection pruning
This will allow removing offmesh connection poly ref from corridor
as soon as offmesh connection anim is triggered (default behavior)
```

<a id="sym-1486266"></a>

## dtCrowd::setEarlyReachTestOptimization

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 483 · prototype

```
void dtCrowd::setEarlyReachTestOptimization(bool bEnable)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485291)

Комментарий исходника

```
[UE]
```

<a id="sym-1486267"></a>

## dtCrowd::setPathOffsetRadiusMultiplier

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 486 · prototype

```
void dtCrowd::setPathOffsetRadiusMultiplier(dtReal RadiusMultiplier)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485297)

Комментарий исходника

```
[UE] Set agent radius multiplier for offseting path from corners
```

<a id="sym-1486268"></a>

## dtCrowd::setSeparationFilter

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 489 · prototype

```
void dtCrowd::setSeparationFilter(dtReal InFilter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485296)

Комментарий исходника

```
[UE] Set separation filter param
```

<a id="sym-1486269"></a>

## dtCrowd::isOutsideCorridor

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 492 · prototype

```
bool dtCrowd::isOutsideCorridor(const int idx) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485292)

Комментарий исходника

```
[UE] Check if agent moved away from its path corridor
```

<a id="sym-1486270"></a>

## dtCrowd::getFilter

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 497 · prototype

```
const dtQueryFilter * dtCrowd::getFilter(const int idx) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485294)

Комментарий исходника

```
Gets the filter used by the crowd.
@param[in]		idx		[UE] The agent index. [Limits: 0 <= value < #getAgentCount()]
@return The filter used by the crowd.
```

<a id="sym-1486271"></a>

## dtCrowd::getEditableFilter

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 502 · prototype

```
dtQueryFilter * dtCrowd::getEditableFilter(const int idx)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485295)

Комментарий исходника

```
Gets the filter used by the crowd.
@param[in]		idx		[UE] The agent index. [Limits: 0 <= value < #getAgentCount()]
@return The filter used by the crowd.
```

<a id="sym-1486272"></a>

## dtCrowd::getQueryExtents

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 506 · function

```
const dtReal * dtCrowd::getQueryExtents() const
```

AST · строки 506–506

```
506 Возвращает m_ext
```

<a id="sym-1486273"></a>

## dtCrowd::getVelocitySampleCount

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 510 · function

```
int dtCrowd::getVelocitySampleCount() const
```

AST · строки 510–510

```
510 Возвращает m_velocitySampleCount
```

<a id="sym-1486274"></a>

## dtCrowd::getGrid

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 514 · function

```
const dtProximityGrid * dtCrowd::getGrid() const
```

AST · строки 514–514

```
514 Возвращает m_grid
```

<a id="sym-1486275"></a>

## dtCrowd::getPathQueue

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 518 · function

```
const dtPathQueue * dtCrowd::getPathQueue() const
```

Применяет унарный оператор & к m_pathq и возвращает результат.

AST · строки 518–518

```
518 Возвращает &m_pathq
```

<a id="sym-1486276"></a>

## dtCrowd::getNavMeshQuery

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 521 · function

```
const dtNavMeshQuery * dtCrowd::getNavMeshQuery() const
```

AST · строки 521–521

```
521 Возвращает m_navquery
```

<a id="sym-1486277"></a>

## dtCrowd::getSharedBoundary

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 524 · function

```
const dtSharedBoundary * dtCrowd::getSharedBoundary() const
```

Применяет унарный оператор & к m_sharedBoundary и возвращает результат.

AST · строки 524–524

```
524 Возвращает &m_sharedBoundary
```

<a id="sym-1486278"></a>

## dtCrowd::getActiveAgents

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 527 · function

```
dtCrowdAgent ** dtCrowd::getActiveAgents() const
```

AST · строки 527–527

```
527 Возвращает m_activeAgents
```

<a id="sym-1486279"></a>

## dtCrowd::getNumActiveAgents

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 529 · function

```
int dtCrowd::getNumActiveAgents() const
```

AST · строки 529–529

```
529 Возвращает m_numActiveAgents
```

<a id="sym-1486280"></a>

## dtCrowd::getAgentIndex

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 531 · function

```
int dtCrowd::getAgentIndex(const dtCrowdAgent * agent) const
```

AST · строки 531–531

```
531 Возвращает (int)(agent - m_agents)
```

<a id="sym-1486281"></a>

## dtCrowd::getAgentAnims

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 534 · function

```
const dtCrowdAgentAnimation * dtCrowd::getAgentAnims() const
```

AST · строки 534–534

```
534 Возвращает m_agentAnims
```

<a id="sym-1486282"></a>

## dtAllocCrowd

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 540 · prototype

```
dtCrowd * dtAllocCrowd()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485238)

Комментарий исходника

```
Allocates a crowd object using the Detour allocator.
@return A crowd object that is ready for initialization, or null on failure.
@ingroup crowd
```

<a id="sym-1486283"></a>

## dtFreeCrowd

Source/Runtime/Navmesh/Public/DetourCrowd/DetourCrowd.h, строка 545 · prototype

```
void dtFreeCrowd(dtCrowd * ptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485239)

Комментарий исходника

```
Frees the specified crowd object using the Detour allocator.
@param[in]		ptr		A crowd object allocated using #dtAllocCrowd
@ingroup crowd
```

<a id="sym-1486284"></a>

## dtLocalBoundary::addSegment

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 51 · prototype

```
void dtLocalBoundary::addSegment(const dtReal dist,const dtReal * seg,int flags=0)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485301)

<a id="sym-1486285"></a>

## dtLocalBoundary::dtLocalBoundary

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 54 · prototype

```
dtLocalBoundary::dtLocalBoundary()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485298)

<a id="sym-1486286"></a>

## dtLocalBoundary::~dtLocalBoundary

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 55 · prototype

```
dtLocalBoundary::~dtLocalBoundary()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485299)

<a id="sym-1486287"></a>

## dtLocalBoundary::reset

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 57 · prototype

```
void dtLocalBoundary::reset()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485300)

<a id="sym-1486288"></a>

## dtLocalBoundary::update

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 60 · prototype

```
void dtLocalBoundary::update(dtPolyRef ref,const dtReal * pos,const dtReal collisionQueryRange,const bool bIgnoreAtEnd,const dtReal * endPos,const dtPolyRef * path,const int npath,const dtReal * moveDir,dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485304)

Комментарий исходника

```
[UE: new sections: link removal, path corridor, direction]
```

<a id="sym-1486289"></a>

## dtLocalBoundary::update

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 66 · prototype

```
void dtLocalBoundary::update(const dtSharedBoundary * sharedData,const int sharedIdx,const dtReal * pos,const dtReal collisionQueryRange,const bool bIgnoreAtEnd,const dtReal * endPos,const dtPolyRef * path,const int npath,const dtReal * moveDir,dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485305)

<a id="sym-1486290"></a>

## dtLocalBoundary::isValid

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 72 · prototype

```
bool dtLocalBoundary::isValid(dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485306)

<a id="sym-1486291"></a>

## dtLocalBoundary::getCenter

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 74 · function

```
const dtReal * dtLocalBoundary::getCenter() const
```

AST · строки 74–74

```
74 Возвращает m_center
```

<a id="sym-1486292"></a>

## dtLocalBoundary::getSegmentCount

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 75 · function

```
int dtLocalBoundary::getSegmentCount() const
```

AST · строки 75–75

```
75 Возвращает m_nsegs
```

<a id="sym-1486293"></a>

## dtLocalBoundary::getSegment

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 76 · function

```
const dtReal * dtLocalBoundary::getSegment(int i) const
```

AST · строки 76–76

```
76 Возвращает m_segs[i].s
```

<a id="sym-1486294"></a>

## dtLocalBoundary::getSegmentFlags

Source/Runtime/Navmesh/Public/DetourCrowd/DetourLocalBoundary.h, строка 77 · function

```
const int dtLocalBoundary::getSegmentFlags(int i) const
```

AST · строки 77–77

```
77 Возвращает m_segs[i].flags
```

<a id="sym-1486295"></a>

## dtObstacleAvoidanceDebugData::dtObstacleAvoidanceDebugData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 47 · prototype

```
dtObstacleAvoidanceDebugData::dtObstacleAvoidanceDebugData()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485311)

<a id="sym-1486296"></a>

## dtObstacleAvoidanceDebugData::~dtObstacleAvoidanceDebugData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 48 · prototype

```
dtObstacleAvoidanceDebugData::~dtObstacleAvoidanceDebugData()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485312)

<a id="sym-1486297"></a>

## dtObstacleAvoidanceDebugData::init

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 50 · prototype

```
bool dtObstacleAvoidanceDebugData::init(const int maxSamples)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485313)

<a id="sym-1486298"></a>

## dtObstacleAvoidanceDebugData::reset

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 51 · prototype

```
void dtObstacleAvoidanceDebugData::reset()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485314)

<a id="sym-1486299"></a>

## dtObstacleAvoidanceDebugData::addSample

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 52 · prototype

```
void dtObstacleAvoidanceDebugData::addSample(const dtReal * vel,const dtReal ssize,const dtReal pen,const dtReal vpen,const dtReal vcpen,const dtReal spen,const dtReal tpen)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485315)

<a id="sym-1486300"></a>

## dtObstacleAvoidanceDebugData::normalizeSamples

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 55 · prototype

```
void dtObstacleAvoidanceDebugData::normalizeSamples()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485317)

<a id="sym-1486301"></a>

## dtObstacleAvoidanceDebugData::getSampleCount

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 57 · function

```
int dtObstacleAvoidanceDebugData::getSampleCount() const
```

AST · строки 57–57

```
57 Возвращает m_nsamples
```

<a id="sym-1486302"></a>

## dtObstacleAvoidanceDebugData::getSampleVelocity

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 58 · function

```
const dtReal * dtObstacleAvoidanceDebugData::getSampleVelocity(const int i) const
```

AST · строки 58–58

```
58 Возвращает &m_vel[i*3]
```

<a id="sym-1486303"></a>

## dtObstacleAvoidanceDebugData::getSampleSize

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 59 · function

```
dtReal dtObstacleAvoidanceDebugData::getSampleSize(const int i) const
```

Возвращает результат индексирования m_ssize значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_ssize.

AST · строки 59–59

```
59 Возвращает m_ssize[i]
```

<a id="sym-1486304"></a>

## dtObstacleAvoidanceDebugData::getSamplePenalty

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 60 · function

```
dtReal dtObstacleAvoidanceDebugData::getSamplePenalty(const int i) const
```

Возвращает результат индексирования m_pen значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_pen.

AST · строки 60–60

```
60 Возвращает m_pen[i]
```

<a id="sym-1486305"></a>

## dtObstacleAvoidanceDebugData::getSampleDesiredVelocityPenalty

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 61 · function

```
dtReal dtObstacleAvoidanceDebugData::getSampleDesiredVelocityPenalty(const int i) const
```

Возвращает результат индексирования m_vpen значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_vpen.

AST · строки 61–61

```
61 Возвращает m_vpen[i]
```

<a id="sym-1486306"></a>

## dtObstacleAvoidanceDebugData::getSampleCurrentVelocityPenalty

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 62 · function

```
dtReal dtObstacleAvoidanceDebugData::getSampleCurrentVelocityPenalty(const int i) const
```

Возвращает результат индексирования m_vcpen значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_vcpen.

AST · строки 62–62

```
62 Возвращает m_vcpen[i]
```

<a id="sym-1486307"></a>

## dtObstacleAvoidanceDebugData::getSamplePreferredSidePenalty

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 63 · function

```
dtReal dtObstacleAvoidanceDebugData::getSamplePreferredSidePenalty(const int i) const
```

Возвращает результат индексирования m_spen значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_spen.

AST · строки 63–63

```
63 Возвращает m_spen[i]
```

<a id="sym-1486308"></a>

## dtObstacleAvoidanceDebugData::getSampleCollisionTimePenalty

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 64 · function

```
dtReal dtObstacleAvoidanceDebugData::getSampleCollisionTimePenalty(const int i) const
```

Возвращает результат индексирования m_tpen значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_tpen.

AST · строки 64–64

```
64 Возвращает m_tpen[i]
```

<a id="sym-1486309"></a>

## dtAllocObstacleAvoidanceDebugData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 78 · prototype

```
dtObstacleAvoidanceDebugData * dtAllocObstacleAvoidanceDebugData()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485309)

<a id="sym-1486310"></a>

## dtFreeObstacleAvoidanceDebugData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 79 · prototype

```
void dtFreeObstacleAvoidanceDebugData(dtObstacleAvoidanceDebugData * ptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485310)

<a id="sym-1486311"></a>

## dtObstacleAvoidanceQuery::dtObstacleAvoidanceQuery

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 113 · prototype

```
dtObstacleAvoidanceQuery::dtObstacleAvoidanceQuery()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485320)

<a id="sym-1486312"></a>

## dtObstacleAvoidanceQuery::~dtObstacleAvoidanceQuery

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 114 · prototype

```
dtObstacleAvoidanceQuery::~dtObstacleAvoidanceQuery()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485321)

<a id="sym-1486313"></a>

## dtObstacleAvoidanceQuery::init

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 116 · prototype

```
bool dtObstacleAvoidanceQuery::init(const int maxCircles,const int maxSegments,const int maxCustomPatterns)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485322)

<a id="sym-1486314"></a>

## dtObstacleAvoidanceQuery::reset

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 118 · prototype

```
void dtObstacleAvoidanceQuery::reset()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485323)

<a id="sym-1486315"></a>

## dtObstacleAvoidanceQuery::addCircle

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 120 · prototype

```
void dtObstacleAvoidanceQuery::addCircle(const dtReal * pos,const dtReal rad,const dtReal * vel,const dtReal * dvel)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485324)

<a id="sym-1486316"></a>

## dtObstacleAvoidanceQuery::addSegment

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 123 · prototype

```
void dtObstacleAvoidanceQuery::addSegment(const dtReal * p,const dtReal * q,int flags=0)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485325)

<a id="sym-1486317"></a>

## dtObstacleAvoidanceQuery::setCustomSamplingPattern

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 126 · prototype

```
bool dtObstacleAvoidanceQuery::setCustomSamplingPattern(int idx,const dtReal * angles,const dtReal * radii,int nsamples)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485328)

Комментарий исходника

```
[UE] store new sampling pattern
```

<a id="sym-1486318"></a>

## dtObstacleAvoidanceQuery::getCustomSamplingPattern

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 129 · prototype

```
bool dtObstacleAvoidanceQuery::getCustomSamplingPattern(int idx,dtReal * angles,dtReal * radii,int * nsamples)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485329)

Комментарий исходника

```
[UE] get custom sampling pattern
```

<a id="sym-1486319"></a>

## dtObstacleAvoidanceQuery::sampleVelocityCustom

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 132 · prototype

```
int dtObstacleAvoidanceQuery::sampleVelocityCustom(const dtReal * pos,const dtReal rad,const dtReal vmax,const dtReal vmult,const dtReal * vel,const dtReal * dvel,dtReal * nvel,const dtObstacleAvoidanceParams * params,dtObstacleAvoidanceDebugData * debug=0)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485330)

Комментарий исходника

```
[UE] sample velocity using custom patterns
```

<a id="sym-1486320"></a>

## dtObstacleAvoidanceQuery::sampleVelocityAdaptive

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 138 · prototype

```
int dtObstacleAvoidanceQuery::sampleVelocityAdaptive(const dtReal * pos,const dtReal rad,const dtReal vmax,const dtReal vmult,const dtReal * vel,const dtReal * dvel,dtReal * nvel,const dtObstacleAvoidanceParams * params,dtObstacleAvoidanceDebugData * debug=0)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485331)

<a id="sym-1486321"></a>

## dtObstacleAvoidanceQuery::sampleVelocity

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 145 · function

```
int dtObstacleAvoidanceQuery::sampleVelocity(const dtReal * pos,const dtReal rad,const dtReal vmax,const dtReal vmult,const dtReal * vel,const dtReal * dvel,dtReal * nvel,const dtObstacleAvoidanceParams * params,dtObstacleAvoidanceDebugData * debug=0)
```

AST · строки 145–154

```
151 Возвращает (params->patternIdx == 0xff) ? sampleVelocityAdaptive(pos, rad, vmax, vmult, vel, dvel, nvel, params, debug) : sampleVelocityCustom(pos, rad, vmax, vmult, vel, dvel, nvel, params, debug)
```

<a id="sym-1486322"></a>

## dtObstacleAvoidanceQuery::getObstacleCircleCount

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 156 · function

```
int dtObstacleAvoidanceQuery::getObstacleCircleCount() const
```

AST · строки 156–156

```
156 Возвращает m_ncircles
```

<a id="sym-1486323"></a>

## dtObstacleAvoidanceQuery::getObstacleCircle

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 157 · function

```
const dtObstacleCircle * dtObstacleAvoidanceQuery::getObstacleCircle(const int i)
```

AST · строки 157–157

```
157 Возвращает &m_circles[i]
```

<a id="sym-1486324"></a>

## dtObstacleAvoidanceQuery::getObstacleSegmentCount

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 159 · function

```
int dtObstacleAvoidanceQuery::getObstacleSegmentCount() const
```

AST · строки 159–159

```
159 Возвращает m_nsegments
```

<a id="sym-1486325"></a>

## dtObstacleAvoidanceQuery::getObstacleSegment

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 160 · function

```
const dtObstacleSegment * dtObstacleAvoidanceQuery::getObstacleSegment(const int i)
```

AST · строки 160–160

```
160 Возвращает &m_segments[i]
```

<a id="sym-1486326"></a>

## dtObstacleAvoidanceQuery::getCustomPatternCount

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 163 · function

```
int dtObstacleAvoidanceQuery::getCustomPatternCount() const
```

AST · строки 163–163

```
163 Возвращает m_maxPatterns
```

<a id="sym-1486327"></a>

## dtObstacleAvoidanceQuery::prepare

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 167 · prototype

```
void dtObstacleAvoidanceQuery::prepare(const dtReal * pos,const dtReal * dvel)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485326)

<a id="sym-1486328"></a>

## dtObstacleAvoidanceQuery::processSample

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 169 · prototype

```
dtReal dtObstacleAvoidanceQuery::processSample(const dtReal * vcand,const dtReal cs,const dtReal * pos,const dtReal rad,const dtReal * vel,const dtReal * dvel,dtObstacleAvoidanceDebugData * debug)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485327)

<a id="sym-1486329"></a>

## dtObstacleAvoidanceQuery::insertCircle

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 174 · prototype

```
dtObstacleCircle * dtObstacleAvoidanceQuery::insertCircle(const dtReal dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486330"></a>

## dtObstacleAvoidanceQuery::insertSegment

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 175 · prototype

```
dtObstacleSegment * dtObstacleAvoidanceQuery::insertSegment(const dtReal dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486331"></a>

## dtAllocObstacleAvoidanceQuery

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 195 · prototype

```
dtObstacleAvoidanceQuery * dtAllocObstacleAvoidanceQuery()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485318)

<a id="sym-1486332"></a>

## dtFreeObstacleAvoidanceQuery

Source/Runtime/Navmesh/Public/DetourCrowd/DetourObstacleAvoidance.h, строка 196 · prototype

```
void dtFreeObstacleAvoidanceQuery(dtObstacleAvoidanceQuery * ptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485319)

<a id="sym-1486333"></a>

## dtPathCorridor::dtPathCorridor

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 53 · prototype

```
dtPathCorridor::dtPathCorridor()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485335)

<a id="sym-1486334"></a>

## dtPathCorridor::~dtPathCorridor

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 54 · prototype

```
dtPathCorridor::~dtPathCorridor()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485336)

<a id="sym-1486335"></a>

## dtPathCorridor::init

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 59 · prototype

```
bool dtPathCorridor::init(const int maxPath)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485337)

Комментарий исходника

```
Allocates the corridor's path buffer.
@param[in]		maxPath		The maximum path size the corridor can handle.
@return True if the initialization succeeded.
```

<a id="sym-1486336"></a>

## dtPathCorridor::reset

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 64 · prototype

```
void dtPathCorridor::reset(dtPolyRef ref,const dtReal * pos)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485338)

Комментарий исходника

```
Resets the path corridor to the specified position.
@param[in]		ref		The polygon reference containing the position.
@param[in]		pos		The new position in the corridor. [(x, y, z)]
```

<a id="sym-1486337"></a>

## dtPathCorridor::findCorners

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 78 · prototype

```
int dtPathCorridor::findCorners(dtReal * cornerVerts,unsigned char * cornerFlags,dtPolyRef * cornerPolys,const int maxCorners,dtNavMeshQuery * navquery,const dtQueryFilter * filter,dtReal pathOffsetDistance,dtReal earlyReachDistance,bool bAllowEarlyReach=true)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485339)

Комментарий исходника

```
Finds the corners in the corridor from the position toward the target. (The straightened path.)
@param[out]	cornerVerts		The corner vertices. [(x, y, z) * cornerCount] [Size: <= maxCorners]
@param[out]	cornerFlags		The flag for each corner. [(flag) * cornerCount] [Size: <= maxCorners]
@param[out]	cornerPolys		The polygon reference for each corner. [(polyRef) * cornerCount]
[Size: <= @p maxCorners]
@param[in]		maxCorners		The maximum number of corners the buffers can hold.
@param[in]		navquery		The query object used to build the corridor.
@param[in]		filter			The filter to apply to the operation.
@param[in]		pathOffsetDistance	[UE] Radius for path offsetting
@param[in]		earlyReachDistance	[UE] Radius for early reach detection
@param[in]		bAllowEarlyReach [UE] Check if corner skipping for EarlyReachTest is available now
@return The number of corners returned in the corner buffers. [0 <= value <= @p maxCorners]
```

<a id="sym-1486338"></a>

## dtPathCorridor::optimizePathVisibility

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 88 · prototype

```
bool dtPathCorridor::optimizePathVisibility(const dtReal * next,const dtReal pathOptimizationRange,dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485340)

Комментарий исходника

```
Attempts to optimize the path if the specified point is visible from the current position.
@param[in]		next					The point to search toward. [(x, y, z])
@param[in]		pathOptimizationRange	The maximum range to search. [Limit: > 0]
@param[in]		navquery				The query object used to build the corridor.
@param[in]		filter					The filter to apply to the operation.
```

<a id="sym-1486339"></a>

## dtPathCorridor::optimizePathTopology

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 94 · prototype

```
bool dtPathCorridor::optimizePathTopology(dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485341)

Комментарий исходника

```
Attempts to optimize the path using a local area search. (Partial replanning.)
@param[in]		navquery	The query object used to build the corridor.
@param[in]		filter		The filter to apply to the operation.
```

<a id="sym-1486340"></a>

## dtPathCorridor::moveOverOffmeshConnection

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 96 · prototype

```
bool dtPathCorridor::moveOverOffmeshConnection(dtPolyRef offMeshConRef,dtPolyRef * refs,const dtReal * agentPos,dtReal * startPos,dtReal * endPos,dtNavMeshQuery * navquery)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485342)

<a id="sym-1486341"></a>

## dtPathCorridor::canMoveOverOffmeshConnection

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 102 · prototype

```
bool dtPathCorridor::canMoveOverOffmeshConnection(dtPolyRef offMeshConRef,dtPolyRef * refs,const dtReal * agentPos,dtReal * startPos,dtReal * endPos,dtNavMeshQuery * navquery) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485343)

Комментарий исходника

```
[UE] check if offmesh connection can be traversed, but don't modify corridor yet
```

<a id="sym-1486342"></a>

## dtPathCorridor::pruneOffmeshConenction

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 107 · prototype

```
void dtPathCorridor::pruneOffmeshConenction(dtPolyRef offMeshConRef)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485344)

Комментарий исходника

```
[UE] remove offmesh connection from corridor
```

<a id="sym-1486343"></a>

## dtPathCorridor::fixPathStart

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 109 · prototype

```
bool dtPathCorridor::fixPathStart(dtPolyRef safeRef,const dtReal * safePos)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485348)

<a id="sym-1486344"></a>

## dtPathCorridor::trimInvalidPath

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 111 · prototype

```
bool dtPathCorridor::trimInvalidPath(dtPolyRef safeRef,const dtReal * safePos,dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485349)

<a id="sym-1486345"></a>

## dtPathCorridor::isValid

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 118 · prototype

```
bool dtPathCorridor::isValid(const int maxLookAhead,dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485350)

Комментарий исходника

```
Checks the current corridor path to see if its polygon references remain valid.
@param[in]		maxLookAhead	The number of polygons from the beginning of the corridor to search.
@param[in]		navquery		The query object used to build the corridor.
@param[in]		filter			The filter to apply to the operation.
```

<a id="sym-1486346"></a>

## dtPathCorridor::movePosition

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 125 · prototype

```
bool dtPathCorridor::movePosition(const dtReal * npos,dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485345)

Комментарий исходника

```
Moves the position from the current location to the desired location, adjusting the corridor
as needed to reflect the change.
@param[in]		npos		The desired new position. [(x, y, z)]
@param[in]		navquery	The query object used to build the corridor.
@param[in]		filter		The filter to apply to the operation.
```

<a id="sym-1486347"></a>

## dtPathCorridor::moveTargetPosition

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 132 · prototype

```
void dtPathCorridor::moveTargetPosition(const dtReal * npos,dtNavMeshQuery * navquery,const dtQueryFilter * filter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485346)

Комментарий исходника

```
Moves the target from the curent location to the desired location, adjusting the corridor
as needed to reflect the change.
@param[in]		npos		The desired new target position. [(x, y, z)]
@param[in]		navquery	The query object used to build the corridor.
@param[in]		filter		The filter to apply to the operation.
```

<a id="sym-1486348"></a>

## dtPathCorridor::setCorridor

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 138 · prototype

```
void dtPathCorridor::setCorridor(const dtReal * target,const dtPolyRef * polys,const int npath)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485347)

Комментарий исходника

```
Loads a new path and target into the corridor.
@param[in]		target		The target location within the last polygon of the path. [(x, y, z)]
@param[in]		path		The path corridor. [(polyRef) * @p npolys]
@param[in]		npath		The number of polygons in the path.
```

<a id="sym-1486349"></a>

## dtPathCorridor::getPos

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 142 · function

```
const dtReal * dtPathCorridor::getPos() const
```

AST · строки 142–142

```
142 Возвращает m_pos
```

<a id="sym-1486350"></a>

## dtPathCorridor::getTarget

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 146 · function

```
const dtReal * dtPathCorridor::getTarget() const
```

AST · строки 146–146

```
146 Возвращает m_target
```

<a id="sym-1486351"></a>

## dtPathCorridor::getFirstPoly

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 150 · function

```
dtPolyRef dtPathCorridor::getFirstPoly() const
```

AST · строки 150–150

```
150 Возвращает m_npath ? m_path[0] : 0
```

<a id="sym-1486352"></a>

## dtPathCorridor::getLastPoly

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 154 · function

```
dtPolyRef dtPathCorridor::getLastPoly() const
```

AST · строки 154–154

```
154 Возвращает m_npath ? m_path[m_npath-1] : 0
```

<a id="sym-1486353"></a>

## dtPathCorridor::getPath

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 158 · function

```
const dtPolyRef * dtPathCorridor::getPath() const
```

AST · строки 158–158

```
158 Возвращает m_path
```

<a id="sym-1486354"></a>

## dtPathCorridor::getPathCount

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 162 · function

```
int dtPathCorridor::getPathCount() const
```

AST · строки 162–162

```
162 Возвращает m_npath
```

<a id="sym-1486355"></a>

## dtPathCorridor::setEarlyReachTest

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 164 · function

```
void dtPathCorridor::setEarlyReachTest(bool enable)
```

Выполняет присваивание m_enableEarlyReach из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в m_enableEarlyReach значение enable
```

<a id="sym-1486356"></a>

## dtPathCorridor::getSegmentAngle

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 166 · function

```
dtReal dtPathCorridor::getSegmentAngle() const
```

AST · строки 166–166

```
166 Возвращает m_moveSegAngle
```

<a id="sym-1486357"></a>

## dtPathCorridor::getNextFixedCorner

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 167 · function

```
const dtReal * dtPathCorridor::getNextFixedCorner() const
```

AST · строки 167–167

```
167 Возвращает &m_nextExpectedCorner[0]
```

<a id="sym-1486358"></a>

## dtPathCorridor::getNextFixedCorner2

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 168 · function

```
const dtReal * dtPathCorridor::getNextFixedCorner2() const
```

AST · строки 168–168

```
168 Возвращает &m_nextExpectedCorner2[0]
```

<a id="sym-1486359"></a>

## dtPathCorridor::hasNextFixedCorner

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 169 · function

```
bool dtPathCorridor::hasNextFixedCorner() const
```

AST · строки 169–169

```
169 Возвращает m_hasNextExpectedCorner
```

<a id="sym-1486360"></a>

## dtPathCorridor::hasNextFixedCorner2

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 170 · function

```
bool dtPathCorridor::hasNextFixedCorner2() const
```

AST · строки 170–170

```
170 Возвращает m_hasNextExpectedCorner2
```

<a id="sym-1486361"></a>

## dtMergeCorridorStartMoved

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 173 · prototype

```
int dtMergeCorridorStartMoved(dtPolyRef * path,const int npath,const int maxPath,const dtPolyRef * visited,const int nvisited)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485332)

<a id="sym-1486362"></a>

## dtMergeCorridorEndMoved

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 176 · prototype

```
int dtMergeCorridorEndMoved(dtPolyRef * path,const int npath,const int maxPath,const dtPolyRef * visited,const int nvisited)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485333)

<a id="sym-1486363"></a>

## dtMergeCorridorStartShortcut

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathCorridor.h, строка 179 · prototype

```
int dtMergeCorridorStartShortcut(dtPolyRef * path,const int npath,const int maxPath,const dtPolyRef * visited,const int nvisited)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485334)

<a id="sym-1486364"></a>

## dtPathQueue::purge

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 67 · prototype

```
void dtPathQueue::purge()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485353)

<a id="sym-1486365"></a>

## dtPathQueue::dtPathQueue

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 70 · prototype

```
dtPathQueue::dtPathQueue()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485351)

<a id="sym-1486366"></a>

## dtPathQueue::~dtPathQueue

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 71 · prototype

```
dtPathQueue::~dtPathQueue()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485352)

<a id="sym-1486367"></a>

## dtPathQueue::init

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 73 · prototype

```
bool dtPathQueue::init(const int maxPathSize,const int maxSearchNodeCount,dtNavMesh * nav)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485354)

<a id="sym-1486368"></a>

## dtPathQueue::update

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 75 · prototype

```
void dtPathQueue::update(const int maxIters)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485355)

<a id="sym-1486369"></a>

## dtPathQueue::request

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 77 · prototype

```
dtPathQueueRef dtPathQueue::request(dtPolyRef startRef,dtPolyRef endRef,const dtReal * startPos,const dtReal * endPos,const dtReal costLimit,const bool requireNavigableEndLocation,const dtQueryFilter * filter,TSharedPtr<dtQuerySpecialLinkFilter> linkFilter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485356)

<a id="sym-1486370"></a>

## dtPathQueue::getRequestStatus

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 82 · prototype

```
dtStatus dtPathQueue::getRequestStatus(dtPathQueueRef ref) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485357)

<a id="sym-1486371"></a>

## dtPathQueue::getPathResult

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 84 · prototype

```
dtStatus dtPathQueue::getPathResult(dtPathQueueRef ref,dtPolyRef * path,int * pathSize,const int maxPath)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485358)

<a id="sym-1486372"></a>

## dtPathQueue::getNavQuery

Source/Runtime/Navmesh/Public/DetourCrowd/DetourPathQueue.h, строка 86 · function

```
const dtNavMeshQuery * dtPathQueue::getNavQuery() const
```

AST · строки 86–86

```
86 Возвращает m_navquery
```

<a id="sym-1486373"></a>

## dtProximityGrid::dtProximityGrid

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 49 · prototype

```
dtProximityGrid::dtProximityGrid()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485362)

<a id="sym-1486374"></a>

## dtProximityGrid::~dtProximityGrid

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 50 · prototype

```
dtProximityGrid::~dtProximityGrid()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485363)

<a id="sym-1486375"></a>

## dtProximityGrid::init

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 52 · prototype

```
bool dtProximityGrid::init(const int maxItems,const dtReal cellSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485364)

<a id="sym-1486376"></a>

## dtProximityGrid::clear

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 54 · prototype

```
void dtProximityGrid::clear()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485365)

<a id="sym-1486377"></a>

## dtProximityGrid::addItem

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 56 · prototype

```
void dtProximityGrid::addItem(const unsigned short id,const dtReal minx,const dtReal miny,const dtReal maxx,const dtReal maxy)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485366)

<a id="sym-1486378"></a>

## dtProximityGrid::queryItems

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 60 · prototype

```
int dtProximityGrid::queryItems(const dtReal minx,const dtReal miny,const dtReal maxx,const dtReal maxy,unsigned short * ids,const int maxIds) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485367)

<a id="sym-1486379"></a>

## dtProximityGrid::getItemCountAt

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 64 · prototype

```
int dtProximityGrid::getItemCountAt(const int x,const int y) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485368)

<a id="sym-1486380"></a>

## dtProximityGrid::getBounds

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 66 · function

```
const int * dtProximityGrid::getBounds() const
```

AST · строки 66–66

```
66 Возвращает m_bounds
```

<a id="sym-1486381"></a>

## dtProximityGrid::getCellSize

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 67 · function

```
const dtReal dtProximityGrid::getCellSize() const
```

AST · строки 67–67

```
67 Возвращает m_cellSize
```

<a id="sym-1486382"></a>

## dtAllocProximityGrid

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 70 · prototype

```
dtProximityGrid * dtAllocProximityGrid()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485359)

<a id="sym-1486383"></a>

## dtFreeProximityGrid

Source/Runtime/Navmesh/Public/DetourCrowd/DetourProximityGrid.h, строка 71 · prototype

```
void dtFreeProximityGrid(dtProximityGrid * ptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485360)

<a id="sym-1486384"></a>

## dtSharedBoundaryData::dtSharedBoundaryData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 33 · function

```
dtSharedBoundaryData::dtSharedBoundaryData()
```

AST · строки 33–33

```
33 Инициализирует — : Filter(nullptr)
33 Пустое тело функции.
```

<a id="sym-1486385"></a>

## dtSharedBoundary::Initialize

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 44 · prototype

```
void dtSharedBoundary::Initialize()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485369)

<a id="sym-1486386"></a>

## dtSharedBoundary::Tick

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 45 · prototype

```
void dtSharedBoundary::Tick(dtReal DeltaTime)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485370)

<a id="sym-1486387"></a>

## dtSharedBoundary::FindData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 47 · prototype

```
int32 dtSharedBoundary::FindData(dtReal * Center,dtReal Radius,dtPolyRef ReqPoly,dtQueryFilter * NavFilter) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485374)

<a id="sym-1486388"></a>

## dtSharedBoundary::FindData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 48 · prototype

```
int32 dtSharedBoundary::FindData(dtReal * Center,dtReal Radius,dtPolyRef ReqPoly,uint8 SingleAreaId) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485375)

<a id="sym-1486389"></a>

## dtSharedBoundary::CacheData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 50 · prototype

```
int32 dtSharedBoundary::CacheData(dtReal * Center,dtReal Radius,dtPolyRef CenterPoly,dtNavMeshQuery * NavQuery,dtQueryFilter * NavFilter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485371)

<a id="sym-1486390"></a>

## dtSharedBoundary::CacheData

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 51 · prototype

```
int32 dtSharedBoundary::CacheData(dtReal * Center,dtReal Radius,dtPolyRef CenterPoly,dtNavMeshQuery * NavQuery,uint8 SingleAreaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485372)

<a id="sym-1486391"></a>

## dtSharedBoundary::FindEdges

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 53 · prototype

```
void dtSharedBoundary::FindEdges(dtSharedBoundaryData & Data,dtPolyRef CenterPoly,dtNavMeshQuery * NavQuery,dtQueryFilter * NavFilter)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485373)

<a id="sym-1486392"></a>

## dtSharedBoundary::HasSample

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 54 · prototype

```
bool dtSharedBoundary::HasSample(int32 Idx) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485376)

<a id="sym-1486393"></a>

## dtSharedBoundary::IsValid

Source/Runtime/Navmesh/Public/DetourCrowd/DetourSharedBoundary.h, строка 58 · prototype

```
bool dtSharedBoundary::IsValid(int32 Idx,dtNavMeshQuery * NavQuery,dtQueryFilter * NavFilter) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485377)

<a id="sym-1486394"></a>

## dtTileCacheMeshProcess::markAreas

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 101 · prototype

```
void dtTileCacheMeshProcess::markAreas(struct dtTileCacheLayer * layer,const dtReal * orig,const dtReal cs,const dtReal ch)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1486395"></a>

## dtTileCacheMeshProcess::markAreas

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 106 · function

```
void dtTileCacheMeshProcess::markAreas(struct dtTileCacheLayer * layer,const float * orig,const float cs,const float ch)
```

Границы Ctags · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1486396"></a>

## dtTileCacheMeshProcess::process

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 110 · prototype

```
void dtTileCacheMeshProcess::process(struct dtNavMeshCreateParams * params,unsigned char * polyAreas,unsigned short * polyFlags)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1486397"></a>

## dtTileCache::dtTileCache

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 118 · prototype

```
dtTileCache::dtTileCache()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485385)

<a id="sym-1486398"></a>

## dtTileCache::~dtTileCache

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 119 · prototype

```
dtTileCache::~dtTileCache()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485386)

<a id="sym-1486399"></a>

## dtTileCache::getAlloc

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 121 · function

```
struct:dtTileCacheAlloc * dtTileCache::getAlloc()
```

AST · строки 121–121

```
121 Возвращает m_talloc
```

<a id="sym-1486400"></a>

## dtTileCache::getCompressor

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 122 · function

```
struct:dtTileCacheCompressor * dtTileCache::getCompressor()
```

AST · строки 122–122

```
122 Возвращает m_tcomp
```

<a id="sym-1486401"></a>

## dtTileCache::getProcessor

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 123 · function

```
struct:dtTileCacheMeshProcess * dtTileCache::getProcessor()
```

AST · строки 123–123

```
123 Возвращает m_tmproc
```

<a id="sym-1486402"></a>

## dtTileCache::getParams

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 124 · function

```
const dtTileCacheParams * dtTileCache::getParams() const
```

Применяет унарный оператор & к m_params и возвращает результат.

AST · строки 124–124

```
124 Возвращает &m_params
```

<a id="sym-1486403"></a>

## dtTileCache::getTileCount

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 126 · function

```
int dtTileCache::getTileCount() const
```

AST · строки 126–126

```
126 Возвращает m_params.maxTiles
```

<a id="sym-1486404"></a>

## dtTileCache::getTile

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 127 · function

```
const dtCompressedTile * dtTileCache::getTile(const int i) const
```

AST · строки 127–127

```
127 Возвращает &m_tiles[i]
```

<a id="sym-1486405"></a>

## dtTileCache::getObstacleCount

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 129 · function

```
int dtTileCache::getObstacleCount() const
```

AST · строки 129–129

```
129 Возвращает m_params.maxObstacles
```

<a id="sym-1486406"></a>

## dtTileCache::getObstacle

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 130 · function

```
const dtTileCacheObstacle * dtTileCache::getObstacle(const int i) const
```

AST · строки 130–130

```
130 Возвращает &m_obstacles[i]
```

<a id="sym-1486407"></a>

## dtTileCache::getObstacleByRef

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 132 · prototype

```
const dtTileCacheObstacle * dtTileCache::getObstacleByRef(dtObstacleRef ref)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485393)

<a id="sym-1486408"></a>

## dtTileCache::getObstacleRef

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 134 · prototype

```
dtObstacleRef dtTileCache::getObstacleRef(const dtTileCacheObstacle * obmin) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485392)

<a id="sym-1486409"></a>

## dtTileCache::init

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 136 · prototype

```
dtStatus dtTileCache::init(const dtTileCacheParams * params,struct dtTileCacheAlloc * talloc,struct dtTileCacheCompressor * tcomp,struct dtTileCacheMeshProcess * tmproc)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485388)

<a id="sym-1486410"></a>

## dtTileCache::getTilesAt

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 141 · prototype

```
int dtTileCache::getTilesAt(const int tx,const int ty,dtCompressedTileRef * tiles,const int maxTiles) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485389)

<a id="sym-1486411"></a>

## dtTileCache::getTileAt

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 143 · prototype

```
dtCompressedTile * dtTileCache::getTileAt(const int tx,const int ty,const int tlayer)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485390)

<a id="sym-1486412"></a>

## dtTileCache::getTileRef

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 144 · prototype

```
dtCompressedTileRef dtTileCache::getTileRef(const dtCompressedTile * tile) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485391)

<a id="sym-1486413"></a>

## dtTileCache::getTileByRef

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 145 · prototype

```
const dtCompressedTile * dtTileCache::getTileByRef(dtCompressedTileRef ref) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485387)

<a id="sym-1486414"></a>

## dtTileCache::addTile

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 147 · prototype

```
dtStatus dtTileCache::addTile(unsigned char * data,const int dataSize,unsigned char flags,dtCompressedTileRef * result)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485394)

<a id="sym-1486415"></a>

## dtTileCache::removeTile

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 149 · prototype

```
dtStatus dtTileCache::removeTile(dtCompressedTileRef ref,unsigned char ** data,int * dataSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485395)

<a id="sym-1486416"></a>

## dtTileCache::addObstacle

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 151 · prototype

```
dtStatus dtTileCache::addObstacle(const dtReal * pos,const dtReal radius,const dtReal height,dtObstacleRef * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486417"></a>

## dtTileCache::removeObstacle

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 152 · prototype

```
dtStatus dtTileCache::removeObstacle(const dtObstacleRef ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486418"></a>

## dtTileCache::queryTiles

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 154 · prototype

```
dtStatus dtTileCache::queryTiles(const dtReal * bmin,const dtReal * bmax,dtCompressedTileRef * results,int * resultCount,const int maxResults) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485398)

<a id="sym-1486419"></a>

## dtTileCache::update

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 157 · prototype

```
dtStatus dtTileCache::update(const dtReal,class dtNavMesh * navmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485399)

<a id="sym-1486420"></a>

## dtTileCache::buildNavMeshTilesAt

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 159 · prototype

```
dtStatus dtTileCache::buildNavMeshTilesAt(const int tx,const int ty,class dtNavMesh * navmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485400)

<a id="sym-1486421"></a>

## dtTileCache::buildNavMeshTile

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 161 · prototype

```
dtStatus dtTileCache::buildNavMeshTile(const dtCompressedTileRef ref,class dtNavMesh * navmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485401)

<a id="sym-1486422"></a>

## dtTileCache::calcTightTileBounds

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 163 · prototype

```
void dtTileCache::calcTightTileBounds(const struct dtTileCacheLayerHeader * header,dtReal * bmin,dtReal * bmax) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485402)

<a id="sym-1486423"></a>

## dtTileCache::getObstacleBounds

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 165 · prototype

```
void dtTileCache::getObstacleBounds(const struct dtTileCacheObstacle * ob,dtReal * bmin,dtReal * bmax) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485403)

<a id="sym-1486424"></a>

## dtTileCache::encodeTileId

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 169 · function

```
dtCompressedTileRef dtTileCache::encodeTileId(unsigned int salt,unsigned int it) const
```

AST · строки 169–172

```
171 Возвращает ((dtCompressedTileRef)salt << m_tileBits) | (dtCompressedTileRef)it
```

<a id="sym-1486425"></a>

## dtTileCache::decodeTileIdSalt

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 175 · function

```
unsigned int dtTileCache::decodeTileIdSalt(dtCompressedTileRef ref) const
```

AST · строки 175–179

```
177 Объявляет — const dtCompressedTileRef saltMask = ((dtCompressedTileRef)1<<m_saltBits)-1;
178 Возвращает (unsigned int)((ref >> m_tileBits) & saltMask)
```

<a id="sym-1486426"></a>

## dtTileCache::decodeTileIdTile

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 182 · function

```
unsigned int dtTileCache::decodeTileIdTile(dtCompressedTileRef ref) const
```

AST · строки 182–186

```
184 Объявляет — const dtCompressedTileRef tileMask = ((dtCompressedTileRef)1<<m_tileBits)-1;
185 Возвращает (unsigned int)(ref & tileMask)
```

<a id="sym-1486427"></a>

## dtTileCache::encodeObstacleId

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 189 · function

```
dtObstacleRef dtTileCache::encodeObstacleId(unsigned int salt,unsigned int it) const
```

AST · строки 189–192

```
191 Возвращает ((dtObstacleRef)salt << 16) | (dtObstacleRef)it
```

<a id="sym-1486428"></a>

## dtTileCache::decodeObstacleIdSalt

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 195 · function

```
unsigned int dtTileCache::decodeObstacleIdSalt(dtObstacleRef ref) const
```

AST · строки 195–199

```
197 Объявляет — const dtObstacleRef saltMask = ((dtObstacleRef)1<<16)-1;
198 Возвращает (unsigned int)((ref >> 16) & saltMask)
```

<a id="sym-1486429"></a>

## dtTileCache::decodeObstacleIdObstacle

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 202 · function

```
unsigned int dtTileCache::decodeObstacleIdObstacle(dtObstacleRef ref) const
```

AST · строки 202–206

```
204 Объявляет — const dtObstacleRef tileMask = ((dtObstacleRef)1<<16)-1;
205 Возвращает (unsigned int)(ref & tileMask)
```

<a id="sym-1486430"></a>

## dtAllocTileCache

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 252 · prototype

```
dtTileCache * dtAllocTileCache()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485378)

<a id="sym-1486431"></a>

## dtFreeTileCache

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCache.h, строка 253 · prototype

```
void dtFreeTileCache(dtTileCache * tc)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485379)

<a id="sym-1486432"></a>

## dtTileCacheLogContext::dtLog

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 119 · prototype

```
void dtTileCacheLogContext::dtLog(const char * format,...)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485469)

Комментарий исходника

```
Logs a message.
@param[in]		category	The category of the message.
@param[in]		format		The message.
```

<a id="sym-1486433"></a>

## dtTileCacheLogContext::doDtLog

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 127 · function

```
void dtTileCacheLogContext::doDtLog(const char *,const int)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1486434"></a>

## dtTileCacheAlloc::~dtTileCacheAlloc

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 134 · prototype

```
dtTileCacheAlloc::~dtTileCacheAlloc()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1486435"></a>

## dtTileCacheAlloc::reset

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 136 · function

```
void dtTileCacheAlloc::reset()
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-1486436"></a>

## dtTileCacheAlloc::alloc

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 140 · function

```
void * dtTileCacheAlloc::alloc(const int size)
```

Возвращает результат dtAlloc с аргументами size, DT_ALLOC_TEMP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает dtAlloc(size, DT_ALLOC_TEMP)
```

<a id="sym-1486437"></a>

## dtTileCacheAlloc::free

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 145 · function

```
void dtTileCacheAlloc::free(void * ptr)
```

Передаёт управление dtFree с аргументами ptr, DT_ALLOC_TEMP. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает dtFree(ptr, DT_ALLOC_TEMP)
```

<a id="sym-1486438"></a>

## dtTileCacheCompressor::maxCompressedSize

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 153 · prototype

```
int dtTileCacheCompressor::maxCompressedSize(const int bufferSize)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1486439"></a>

## dtTileCacheCompressor::compress

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 154 · prototype

```
dtStatus dtTileCacheCompressor::compress(const unsigned char * buffer,const int bufferSize,unsigned char * compressed,const int maxCompressedSize,int * compressedSize)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1486440"></a>

## dtTileCacheCompressor::decompress

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 156 · prototype

```
dtStatus dtTileCacheCompressor::decompress(const unsigned char * compressed,const int compressedSize,unsigned char * buffer,const int maxBufferSize,int * bufferSize)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1486441"></a>

## dtFixedArray::operator =

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 166 · prototype

```
T * dtFixedArray::operator =(T * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486442"></a>

## dtFixedArray::operator =

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 167 · prototype

```
void dtFixedArray::operator =(dtFixedArray<T> & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486443"></a>

## dtFixedArray::dtFixedArray

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 168 · prototype

```
dtFixedArray::dtFixedArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1486444"></a>

## dtFixedArray::dtFixedArray

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 170 · function

```
dtFixedArray::dtFixedArray(dtTileCacheAlloc * a,const int s)
```

AST · строки 170–170

```
170 Инициализирует — : m_alloc(a), m_ptr((T*)a->alloc(sizeof(T)*s)), m_size(s)
170 Пустое тело функции.
```

<a id="sym-1486445"></a>

## dtFixedArray::~dtFixedArray

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 171 · function

```
dtFixedArray::~dtFixedArray()
```

AST · строки 171–171

```
171 Если (m_alloc)
171   Вызывает m_alloc->free(m_ptr)
```

<a id="sym-1486446"></a>

## dtFixedArray::operator T*

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 172 · function

```
dtFixedArray::operator T*()
```

Границы Ctags · строки 172–172

```
172 Возвращает m_ptr
```

<a id="sym-1486447"></a>

## dtFixedArray::size

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 173 · function

```
int dtFixedArray::size() const
```

AST · строки 173–173

```
173 Возвращает m_size
```

<a id="sym-1486448"></a>

## dtFixedArray::set

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 174 · function

```
void dtFixedArray::set(unsigned char v)
```

AST · строки 174–174

```
174 Вызывает memset((void*)m_ptr, v, sizeof(T)*m_size)
```

<a id="sym-1486449"></a>

## getDirOffsetX

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 177 · function

```
int getDirOffsetX(int dir)
```

AST · строки 177–181

```
179 Объявляет — const int offset[4] = { -1, 0, 1, 0, };
180 Возвращает offset[dir&0x03]
```

<a id="sym-1486450"></a>

## getDirOffsetY

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 183 · function

```
int getDirOffsetY(int dir)
```

AST · строки 183–187

```
185 Объявляет — const int offset[4] = { 0, 1, 0, -1 };
186 Возвращает offset[dir&0x03]
```

<a id="sym-1486451"></a>

## dtBuildTileCacheLayer

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 190 · prototype

```
dtStatus dtBuildTileCacheLayer(dtTileCacheCompressor * comp,dtTileCacheLayerHeader * header,const unsigned short * heights,const unsigned char * areas,const unsigned char * cons,unsigned char ** outData,int * outDataSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485465)

<a id="sym-1486452"></a>

## dtFreeTileCacheLayer

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 197 · prototype

```
void dtFreeTileCacheLayer(dtTileCacheAlloc * alloc,dtTileCacheLayer * layer)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485466)

<a id="sym-1486453"></a>

## dtDecompressTileCacheLayer

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 199 · prototype

```
dtStatus dtDecompressTileCacheLayer(dtTileCacheAlloc * alloc,dtTileCacheCompressor * comp,const unsigned char * compressed,const int compressedSize,dtTileCacheLayer ** layerOut)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485467)

<a id="sym-1486454"></a>

## dtAllocTileCacheContourSet

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 203 · prototype

```
dtTileCacheContourSet * dtAllocTileCacheContourSet(dtTileCacheAlloc * alloc)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485404)

<a id="sym-1486455"></a>

## dtFreeTileCacheContourSet

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 204 · prototype

```
void dtFreeTileCacheContourSet(dtTileCacheAlloc * alloc,dtTileCacheContourSet * cset)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485405)

<a id="sym-1486456"></a>

## dtAllocTileCachePolyMesh

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 206 · prototype

```
dtTileCachePolyMesh * dtAllocTileCachePolyMesh(dtTileCacheAlloc * alloc)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485408)

<a id="sym-1486457"></a>

## dtFreeTileCachePolyMesh

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 207 · prototype

```
void dtFreeTileCachePolyMesh(dtTileCacheAlloc * alloc,dtTileCachePolyMesh * lmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485409)

<a id="sym-1486458"></a>

## dtAllocTileCacheClusterSet

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 211 · prototype

```
dtTileCacheClusterSet * dtAllocTileCacheClusterSet(dtTileCacheAlloc * alloc)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485406)

<a id="sym-1486459"></a>

## dtFreeTileCacheClusterSet

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 212 · prototype

```
void dtFreeTileCacheClusterSet(dtTileCacheAlloc * alloc,dtTileCacheClusterSet * clusters)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485407)

<a id="sym-1486460"></a>

## dtAllocTileCachePolyMeshDetail

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 215 · prototype

```
dtTileCachePolyMeshDetail * dtAllocTileCachePolyMeshDetail(dtTileCacheAlloc * alloc)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485410)

<a id="sym-1486461"></a>

## dtFreeTileCachePolyMeshDetail

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 216 · prototype

```
void dtFreeTileCachePolyMeshDetail(dtTileCacheAlloc * alloc,dtTileCachePolyMeshDetail * dmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485411)

<a id="sym-1486462"></a>

## dtAllocTileCacheDistanceField

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 218 · prototype

```
dtTileCacheDistanceField * dtAllocTileCacheDistanceField(dtTileCacheAlloc * alloc)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485412)

<a id="sym-1486463"></a>

## dtFreeTileCacheDistanceField

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 219 · prototype

```
void dtFreeTileCacheDistanceField(dtTileCacheAlloc * alloc,dtTileCacheDistanceField * dfield)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485413)

<a id="sym-1486464"></a>

## dtMarkCylinderArea

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 222 · prototype

```
dtStatus dtMarkCylinderArea(dtTileCacheLayer & layer,const dtReal * orig,const dtReal cs,const dtReal ch,const dtReal * pos,const dtReal radius,const dtReal height,const unsigned char areaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485456)

<a id="sym-1486465"></a>

## dtMarkBoxArea

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 226 · prototype

```
dtStatus dtMarkBoxArea(dtTileCacheLayer & layer,const dtReal * orig,const dtReal cs,const dtReal ch,const dtReal * pos,const dtReal * extent,const unsigned char areaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485457)

Комментарий исходника

```
@UE BEGIN: more shapes
```

<a id="sym-1486466"></a>

## dtMarkConvexArea

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 229 · prototype

```
dtStatus dtMarkConvexArea(dtTileCacheLayer & layer,const dtReal * orig,const dtReal cs,const dtReal ch,const dtReal * verts,const int nverts,const dtReal hmin,const dtReal hmax,const unsigned char areaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485459)

<a id="sym-1486467"></a>

## dtReplaceCylinderArea

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 232 · prototype

```
dtStatus dtReplaceCylinderArea(dtTileCacheLayer & layer,const dtReal * orig,const dtReal cs,const dtReal ch,const dtReal * pos,const dtReal radius,const dtReal height,const unsigned char areaId,const unsigned char filterAreaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485460)

<a id="sym-1486468"></a>

## dtReplaceBoxArea

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 236 · prototype

```
dtStatus dtReplaceBoxArea(dtTileCacheLayer & layer,const dtReal * orig,const dtReal cs,const dtReal ch,const dtReal * pos,const dtReal * extent,const unsigned char areaId,const unsigned char filterAreaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485461)

<a id="sym-1486469"></a>

## dtReplaceConvexArea

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 239 · prototype

```
dtStatus dtReplaceConvexArea(dtTileCacheLayer & layer,const dtReal * orig,const dtReal cs,const dtReal ch,const dtReal * verts,const int nverts,const dtReal hmin,const dtReal hmax,const unsigned char areaId,const unsigned char filterAreaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485462)

<a id="sym-1486470"></a>

## dtReplaceArea

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 243 · prototype

```
dtStatus dtReplaceArea(dtTileCacheLayer & layer,const unsigned char areaId,const unsigned char filterAreaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485463)

<a id="sym-1486471"></a>

## dtBuildTileCacheDistanceField

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 249 · prototype

```
dtStatus dtBuildTileCacheDistanceField(dtTileCacheAlloc * alloc,dtTileCacheLayer & layer,dtTileCacheDistanceField & dfield)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485501)

Комментарий исходника

```
@UE BEGIN: renamed building regions to dtBuildTileCacheRegionsMonotone, added new region generation
```

<a id="sym-1486472"></a>

## dtBuildTileCacheRegions

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 251 · prototype

```
dtStatus dtBuildTileCacheRegions(dtTileCacheAlloc * alloc,const int minRegionArea,const int mergeRegionArea,dtTileCacheLayer & layer,dtTileCacheDistanceField dfield)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485513)

<a id="sym-1486473"></a>

## dtBuildTileCacheRegionsMonotone

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 255 · prototype

```
dtStatus dtBuildTileCacheRegionsMonotone(dtTileCacheAlloc * alloc,const int minRegionArea,const int mergeRegionArea,dtTileCacheLayer & layer)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485520)

<a id="sym-1486474"></a>

## dtBuildTileCacheRegionsChunky

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 259 · prototype

```
dtStatus dtBuildTileCacheRegionsChunky(dtTileCacheAlloc * alloc,const int minRegionArea,const int mergeRegionArea,dtTileCacheLayer & layer,int regionChunkSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485521)

<a id="sym-1486475"></a>

## dtBuildTileCacheContours

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 264 · prototype

```
dtStatus dtBuildTileCacheContours(dtTileCacheAlloc * alloc,dtTileCacheLayer & layer,const int walkableClimb,const dtReal maxError,const dtReal simplificationElevationRatio,const dtReal cs,const dtReal ch,dtTileCacheContourSet & lcset,dtTileCacheClusterSet & lclusters,const bool skipContourSimplification=false)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485428)

<a id="sym-1486476"></a>

## dtBuildTileCachePolyMesh

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 277 · prototype

```
dtStatus dtBuildTileCachePolyMesh(dtTileCacheAlloc * alloc,dtTileCacheLogContext * ctx,dtTileCacheContourSet & lcset,dtTileCachePolyMesh & mesh,const int walkableClimb)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485455)

<a id="sym-1486477"></a>

## dtBuildTileCachePolyMeshDetail

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 284 · prototype

```
dtStatus dtBuildTileCachePolyMeshDetail(dtTileCacheAlloc * alloc,const dtReal cs,const dtReal ch,const dtReal sampleDist,const dtReal sampleMaxError,dtTileCacheLayer & layer,dtTileCachePolyMesh & lmesh,dtTileCachePolyMeshDetail & dmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485497)

Комментарий исходника

```
@UE BEGIN
```

<a id="sym-1486478"></a>

## dtBuildTileCacheClusters

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 292 · prototype

```
dtStatus dtBuildTileCacheClusters(dtTileCacheAlloc * alloc,dtTileCacheClusterSet & lclusters,dtTileCachePolyMesh & lmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485464)

<a id="sym-1486479"></a>

## dtTileCacheHeaderSwapEndian

Source/Runtime/Navmesh/Public/DetourTileCache/DetourTileCacheBuilder.h, строка 303 · prototype

```
bool dtTileCacheHeaderSwapEndian(unsigned char * data,const int dataSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485468)

Комментарий исходника

```
Swaps the endianess of the compressed tile data's header (#dtTileCacheLayerHeader).
Tile layer data does not need endian swapping as it consist only of bytes.
UE: not anymore, there are short types as well now
@param[in,out]	data		The tile data array.
@param[in]		dataSize	The size of the data array.
```

<a id="sym-1486480"></a>

## rcSin

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 33 · function

```
float rcSin(float x)
```

Возвращает результат sinf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает sinf(x)
```

<a id="sym-1486481"></a>

## rcSin

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 38 · function

```
double rcSin(double x)
```

Возвращает результат sin с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает sin(x)
```

<a id="sym-1486482"></a>

## rcCos

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 43 · function

```
float rcCos(float x)
```

Возвращает результат cosf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает cosf(x)
```

<a id="sym-1486483"></a>

## rcCos

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 48 · function

```
double rcCos(double x)
```

Возвращает результат cos с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает cos(x)
```

<a id="sym-1486484"></a>

## rcFloor

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 53 · function

```
float rcFloor(float x)
```

Возвращает результат floorf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает floorf(x)
```

<a id="sym-1486485"></a>

## rcFloor

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 58 · function

```
double rcFloor(double x)
```

Возвращает результат floor с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает floor(x)
```

<a id="sym-1486486"></a>

## rcCeil

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 63 · function

```
float rcCeil(float x)
```

Возвращает результат ceilf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает ceilf(x)
```

<a id="sym-1486487"></a>

## rcCeil

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 68 · function

```
double rcCeil(double x)
```

Возвращает результат ceil с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает ceil(x)
```

<a id="sym-1486488"></a>

## rcAbs

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 73 · function

```
float rcAbs(float x)
```

Возвращает результат fabsf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает fabsf(x)
```

<a id="sym-1486489"></a>

## rcAbs

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 78 · function

```
double rcAbs(double x)
```

Возвращает результат fabs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает fabs(x)
```

<a id="sym-1486490"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 159 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRecast,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1486491"></a>

## rcContext::rcContext

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 170 · function

```
rcContext::rcContext(bool state=true)
```

AST · строки 170–170

```
170 Инициализирует — : m_logEnabled(state), m_timerEnabled(state)
170 Пустое тело функции.
```

<a id="sym-1486492"></a>

## rcContext::~rcContext

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 171 · prototype

```
rcContext::~rcContext()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1486493"></a>

## rcContext::enableLog

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 175 · function

```
void rcContext::enableLog(bool state)
```

Выполняет присваивание m_logEnabled из state. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в m_logEnabled значение state
```

<a id="sym-1486494"></a>

## rcContext::resetLog

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 178 · function

```
void rcContext::resetLog()
```

AST · строки 178–178

```
178 Если (m_logEnabled)
178   Вызывает doResetLog()
```

<a id="sym-1486495"></a>

## rcContext::log

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 183 · prototype

```
void rcContext::log(const rcLogCategory category,const char * format,...)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485526)

Комментарий исходника

```
Logs a message.
@param[in]		category	The category of the message.
@param[in]		format		The message.
```

<a id="sym-1486496"></a>

## rcContext::enableTimer

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 187 · function

```
void rcContext::enableTimer(bool state)
```

Выполняет присваивание m_timerEnabled из state. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–187

```
187 Записывает в m_timerEnabled значение state
```

<a id="sym-1486497"></a>

## rcContext::resetTimers

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 190 · function

```
void rcContext::resetTimers()
```

AST · строки 190–190

```
190 Если (m_timerEnabled)
190   Вызывает doResetTimers()
```

<a id="sym-1486498"></a>

## rcContext::startTimer

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 194 · function

```
void rcContext::startTimer(const rcTimerLabel label)
```

AST · строки 194–194

```
194 Если (m_timerEnabled)
194   Вызывает doStartTimer(label)
```

<a id="sym-1486499"></a>

## rcContext::stopTimer

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 198 · function

```
void rcContext::stopTimer(const rcTimerLabel label)
```

AST · строки 198–198

```
198 Если (m_timerEnabled)
198   Вызывает doStopTimer(label)
```

<a id="sym-1486500"></a>

## rcContext::getAccumulatedTime

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 203 · function

```
int rcContext::getAccumulatedTime(const rcTimerLabel label) const
```

AST · строки 203–203

```
203 Возвращает m_timerEnabled ? doGetAccumulatedTime(label) : -1
```

<a id="sym-1486501"></a>

## rcContext::doResetLog

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 208 · function

```
void rcContext::doResetLog()
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1486502"></a>

## rcContext::doLog

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 214 · function

```
void rcContext::doLog(const rcLogCategory,const char *,const int)
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1486503"></a>

## rcContext::doResetTimers

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 217 · function

```
void rcContext::doResetTimers()
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1486504"></a>

## rcContext::doStartTimer

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 221 · function

```
void rcContext::doStartTimer(const rcTimerLabel)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1486505"></a>

## rcContext::doStopTimer

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 225 · function

```
void rcContext::doStopTimer(const rcTimerLabel)
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1486506"></a>

## rcContext::doGetAccumulatedTime

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 230 · function

```
int rcContext::doGetAccumulatedTime(const rcTimerLabel) const
```

AST · строки 230–230

```
230 Возвращает -1
```

<a id="sym-1486507"></a>

## rcAllocHeightfield

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 578 · prototype

```
rcHeightfield * rcAllocHeightfield()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485527)

Комментарий исходника

```
Allocates a heightfield object using the Recast allocator.
@return A heightfield that is ready for initialization, or null on failure.
@ingroup recast
@see rcCreateHeightfield, rcFreeHeightField
```

<a id="sym-1486508"></a>

## rcFreeHeightField

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 584 · prototype

```
void rcFreeHeightField(rcHeightfield * hf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485528)

Комментарий исходника

```
Frees the specified heightfield object using the Recast allocator.
@param[in]		hf	A heightfield allocated using #rcAllocHeightfield
@ingroup recast
@see rcAllocHeightfield
```

<a id="sym-1486509"></a>

## rcAllocCompactHeightfield

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 590 · prototype

```
rcCompactHeightfield * rcAllocCompactHeightfield()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485529)

Комментарий исходника

```
Allocates a compact heightfield object using the Recast allocator.
@return A compact heightfield that is ready for initialization, or null on failure.
@ingroup recast
@see rcBuildCompactHeightfield, rcFreeCompactHeightfield
```

<a id="sym-1486510"></a>

## rcFreeCompactHeightfield

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 596 · prototype

```
void rcFreeCompactHeightfield(rcCompactHeightfield * chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485530)

Комментарий исходника

```
Frees the specified compact heightfield object using the Recast allocator.
@param[in]		chf		A compact heightfield allocated using #rcAllocCompactHeightfield
@ingroup recast
@see rcAllocCompactHeightfield
```

<a id="sym-1486511"></a>

## rcAllocHeightfieldLayerSet

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 602 · prototype

```
rcHeightfieldLayerSet * rcAllocHeightfieldLayerSet()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485531)

Комментарий исходника

```
Allocates a heightfield layer set using the Recast allocator.
@return A heightfield layer set that is ready for initialization, or null on failure.
@ingroup recast
@see rcBuildHeightfieldLayers, rcFreeHeightfieldLayerSet
```

<a id="sym-1486512"></a>

## rcFreeHeightfieldLayerSet

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 608 · prototype

```
void rcFreeHeightfieldLayerSet(rcHeightfieldLayerSet * lset)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485532)

Комментарий исходника

```
Frees the specified heightfield layer set using the Recast allocator.
@param[in]		lset	A heightfield layer set allocated using #rcAllocHeightfieldLayerSet
@ingroup recast
@see rcAllocHeightfieldLayerSet
```

<a id="sym-1486513"></a>

## rcAllocContourSet

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 614 · prototype

```
rcContourSet * rcAllocContourSet()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485533)

Комментарий исходника

```
Allocates a contour set object using the Recast allocator.
@return A contour set that is ready for initialization, or null on failure.
@ingroup recast
@see rcBuildContours, rcFreeContourSet
```

<a id="sym-1486514"></a>

## rcFreeContourSet

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 620 · prototype

```
void rcFreeContourSet(rcContourSet * cset)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485534)

Комментарий исходника

```
Frees the specified contour set using the Recast allocator.
@param[in]		cset	A contour set allocated using #rcAllocContourSet
@ingroup recast
@see rcAllocContourSet
```

<a id="sym-1486515"></a>

## rcAllocClusterSet

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 628 · prototype

```
rcClusterSet * rcAllocClusterSet()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485535)

Комментарий исходника

```
Allocates a cluster set object using the Recast allocator.
@return A cluster set that is ready for initialization, or null on failure.
@ingroup recast
@see rcBuildClusters, rcFreeClusterSet
```

<a id="sym-1486516"></a>

## rcFreeClusterSet

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 634 · prototype

```
void rcFreeClusterSet(rcClusterSet * clset)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485536)

Комментарий исходника

```
Frees the specified cluster set using the Recast allocator.
@param[in]		clset	A cluster set allocated using #rcAllocClusterSet
@ingroup recast
@see rcAllocClusterSet
```

<a id="sym-1486517"></a>

## rcAllocPolyMesh

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 642 · prototype

```
rcPolyMesh * rcAllocPolyMesh()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485537)

Комментарий исходника

```
Allocates a polygon mesh object using the Recast allocator.
@return A polygon mesh that is ready for initialization, or null on failure.
@ingroup recast
@see rcBuildPolyMesh, rcFreePolyMesh
```

<a id="sym-1486518"></a>

## rcFreePolyMesh

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 648 · prototype

```
void rcFreePolyMesh(rcPolyMesh * pmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485538)

Комментарий исходника

```
Frees the specified polygon mesh using the Recast allocator.
@param[in]		pmesh	A polygon mesh allocated using #rcAllocPolyMesh
@ingroup recast
@see rcAllocPolyMesh
```

<a id="sym-1486519"></a>

## rcAllocPolyMeshDetail

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 654 · prototype

```
rcPolyMeshDetail * rcAllocPolyMeshDetail()
```

[Разбор связанной реализации](symbols-1486.md#sym-1485539)

Комментарий исходника

```
Allocates a detail mesh object using the Recast allocator.
@return A detail mesh that is ready for initialization, or null on failure.
@ingroup recast
@see rcBuildPolyMeshDetail, rcFreePolyMeshDetail
```

<a id="sym-1486520"></a>

## rcFreePolyMeshDetail

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 660 · prototype

```
void rcFreePolyMeshDetail(rcPolyMeshDetail * dmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485540)

Комментарий исходника

```
Frees the specified detail mesh using the Recast allocator.
@param[in]		dmesh	A detail mesh allocated using #rcAllocPolyMeshDetail
@ingroup recast
@see rcAllocPolyMeshDetail
```

<a id="sym-1486521"></a>

## rcSwap

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 748 · function

```
void rcSwap(T & a,T & b)
```

AST · строки 748–748

```
748 Объявляет — T t = a;
748 Записывает в a значение b
748 Записывает в b значение t
```

<a id="sym-1486522"></a>

## rcMin

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 754 · function

```
T rcMin(T a,T b)
```

AST · строки 754–754

```
754 Возвращает a < b ? a : b
```

<a id="sym-1486523"></a>

## rcMin

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 756 · function

```
rcReal rcMin(rcReal a,rcReal b)
```

AST · строки 756–756

```
756 Возвращает rcMin<rcReal>(a, b)
```

<a id="sym-1486524"></a>

## rcMax

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 762 · function

```
T rcMax(T a,T b)
```

AST · строки 762–762

```
762 Возвращает a > b ? a : b
```

<a id="sym-1486525"></a>

## rcMax

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 764 · function

```
rcReal rcMax(rcReal a,rcReal b)
```

AST · строки 764–764

```
764 Возвращает rcMax<rcReal>(a, b)
```

<a id="sym-1486526"></a>

## rcAbs

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 769 · function

```
T rcAbs(T a)
```

AST · строки 769–769

```
769 Возвращает a < 0 ? -a : a
```

<a id="sym-1486527"></a>

## rcSqr

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 774 · function

```
T rcSqr(T a)
```

AST · строки 774–774

```
774 Возвращает a*a
```

<a id="sym-1486528"></a>

## rcClamp

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 781 · function

```
T rcClamp(T v,T mn,T mx)
```

AST · строки 781–781

```
781 Возвращает v < mn ? mn : (v > mx ? mx : v)
```

<a id="sym-1486529"></a>

## rcClamp

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 783 · function

```
rcReal rcClamp(rcReal v,rcReal mn,rcReal mx)
```

AST · строки 783–783

```
783 Возвращает v < mn ? mn : (v > mx ? mx : v)
```

<a id="sym-1486530"></a>

## rcSqrt

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 788 · prototype

```
rcReal rcSqrt(rcReal x)
```

Комментарий исходника

```
Returns the square root of the value.
@param[in]		x	The value.
@return The square root of the vlaue.
```

<a id="sym-1486531"></a>

## rcVcross

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 798 · function

```
void rcVcross(rcReal * dest,const rcReal * v1,const rcReal * v2)
```

AST · строки 798–803

```
800 Записывает в dest[0] значение v1[1]*v2[2] - v1[2]*v2[1]
801 Записывает в dest[1] значение v1[2]*v2[0] - v1[0]*v2[2]
802 Записывает в dest[2] значение v1[0]*v2[1] - v1[1]*v2[0]
```

<a id="sym-1486532"></a>

## rcVdot

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 809 · function

```
rcReal rcVdot(const rcReal * v1,const rcReal * v2)
```

AST · строки 809–812

```
811 Возвращает v1[0]*v2[0] + v1[1]*v2[1] + v1[2]*v2[2]
```

<a id="sym-1486533"></a>

## rcVmad

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 819 · function

```
void rcVmad(rcReal * dest,const rcReal * v1,const rcReal * v2,const rcReal s)
```

AST · строки 819–824

```
821 Записывает в dest[0] значение v1[0]+v2[0]*s
822 Записывает в dest[1] значение v1[1]+v2[1]*s
823 Записывает в dest[2] значение v1[2]+v2[2]*s
```

<a id="sym-1486534"></a>

## rcVadd

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 830 · function

```
void rcVadd(rcReal * dest,const rcReal * v1,const rcReal * v2)
```

AST · строки 830–835

```
832 Записывает в dest[0] значение v1[0]+v2[0]
833 Записывает в dest[1] значение v1[1]+v2[1]
834 Записывает в dest[2] значение v1[2]+v2[2]
```

<a id="sym-1486535"></a>

## rcVsub

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 841 · function

```
void rcVsub(rcReal * dest,const rcReal * v1,const rcReal * v2)
```

AST · строки 841–846

```
843 Записывает в dest[0] значение v1[0]-v2[0]
844 Записывает в dest[1] значение v1[1]-v2[1]
845 Записывает в dest[2] значение v1[2]-v2[2]
```

<a id="sym-1486536"></a>

## rcVmin

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 851 · function

```
void rcVmin(rcReal * mn,const rcReal * v)
```

AST · строки 851–856

```
853 Записывает в mn[0] значение rcMin(mn[0], v[0])
854 Записывает в mn[1] значение rcMin(mn[1], v[1])
855 Записывает в mn[2] значение rcMin(mn[2], v[2])
```

<a id="sym-1486537"></a>

## rcVmax

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 861 · function

```
void rcVmax(rcReal * mx,const rcReal * v)
```

AST · строки 861–866

```
863 Записывает в mx[0] значение rcMax(mx[0], v[0])
864 Записывает в mx[1] значение rcMax(mx[1], v[1])
865 Записывает в mx[2] значение rcMax(mx[2], v[2])
```

<a id="sym-1486538"></a>

## rcVcopy

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 871 · function

```
void rcVcopy(rcReal * dest,const rcReal * v)
```

AST · строки 871–876

```
873 Записывает в dest[0] значение v[0]
874 Записывает в dest[1] значение v[1]
875 Записывает в dest[2] значение v[2]
```

<a id="sym-1486539"></a>

## rcVdist

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 882 · function

```
rcReal rcVdist(const rcReal * v1,const rcReal * v2)
```

AST · строки 882–888

```
884 Объявляет — rcReal dx = v2[0] - v1[0];
885 Объявляет — rcReal dy = v2[1] - v1[1];
886 Объявляет — rcReal dz = v2[2] - v1[2];
887 Возвращает rcSqrt(dx*dx + dy*dy + dz*dz)
```

<a id="sym-1486540"></a>

## rcVdistSqr

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 894 · function

```
rcReal rcVdistSqr(const rcReal * v1,const rcReal * v2)
```

AST · строки 894–900

```
896 Объявляет — rcReal dx = v2[0] - v1[0];
897 Объявляет — rcReal dy = v2[1] - v1[1];
898 Объявляет — rcReal dz = v2[2] - v1[2];
899 Возвращает dx*dx + dy*dy + dz*dz
```

<a id="sym-1486541"></a>

## rcVnormalize

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 904 · function

```
void rcVnormalize(rcReal * v)
```

AST · строки 904–910

```
906 Объявляет — rcReal d = 1.0f / rcSqrt(rcSqr(v[0]) + rcSqr(v[1]) + rcSqr(v[2]));
907 Обновляет v[0] операцией *= с d
908 Обновляет v[1] операцией *= с d
909 Обновляет v[2] операцией *= с d
```

<a id="sym-1486542"></a>

## rcCalcTriNormals

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 920 · prototype

```
void rcCalcTriNormals(const rcReal * verts,const int nv,const int * tris,const int nt,rcReal * norms)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485546)

Комментарий исходника

```
@UE BEGIN
Calculates the normals of each triangles in an array
@ingroup recast
@param[in]		verts	An array of vertices. [(x, y, z) * @p nv]
@param[in]		nv		The number of vertices in the @p verts array.
@param[in]		tris	The triangle vertex indices. [(vertA, vertB, vertC) * @p nt]
@param[in]		nt		The number of triangles.
@param[out]	norms	The normal vector of each triangle. [(x, y, z) * @p nt]
```

<a id="sym-1486543"></a>

## rcCalcBounds

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 934 · prototype

```
void rcCalcBounds(const rcReal * verts,int nv,rcReal * bmin,rcReal * bmax)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485541)

Комментарий исходника

```
Calculates the bounding box of an array of vertices.
@ingroup recast
@param[in]		verts	An array of vertices. [(x, y, z) * @p nv]
@param[in]		nv		The number of vertices in the @p verts array.
@param[out]	bmin	The minimum bounds of the AABB. [(x, y, z)] [Units: wu]
@param[out]	bmax	The maximum bounds of the AABB. [(x, y, z)] [Units: wu]
```

<a id="sym-1486544"></a>

## rcCalcGridSize

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 943 · prototype

```
void rcCalcGridSize(const rcReal * bmin,const rcReal * bmax,rcReal cs,int * w,int * h)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485542)

Комментарий исходника

```
Calculates the grid size based on the bounding box and grid cell size.
@ingroup recast
@param[in]		bmin	The minimum bounds of the AABB. [(x, y, z)] [Units: wu]
@param[in]		bmax	The maximum bounds of the AABB. [(x, y, z)] [Units: wu]
@param[in]		cs		The xz-plane cell size. [Limit: > 0] [Units: wu]
@param[out]	w		The width along the x-axis. [Limit: >= 0] [Units: vx]
@param[out]	h		The height along the z-axis. [Limit: >= 0] [Units: vx]
```

<a id="sym-1486545"></a>

## rcCreateHeightfield

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 956 · prototype

```
bool rcCreateHeightfield(rcContext * ctx,rcHeightfield & hf,int width,int height,const rcReal * bmin,const rcReal * bmax,rcReal cs,rcReal ch,bool bAllocateTempSpanColumns=false)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485543)

Комментарий исходника

```
Initializes a new heightfield.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in,out]	hf		The allocated heightfield to initialize.
@param[in]		width	The width of the field along the x-axis. [Limit: >= 0] [Units: vx]
@param[in]		height	The height of the field along the z-axis. [Limit: >= 0] [Units: vx]
@param[in]		bmin	The minimum bounds of the field's AABB. [(x, y, z)] [Units: wu]
@param[in]		bmax	The maximum bounds of the field's AABB. [(x, y, z)] [Units: wu]
@param[in]		cs		The xz-plane cell size to use for the field. [Limit: > 0] [Units: wu]
@param[in]		ch		The y-axis cell size to use for field. [Limit: > 0] [Units: wu]
@param[in]		bAllocateTempSpanColumns	Indicate if we need to allocate the heightfield's tempSpanColumns.
```

<a id="sym-1486546"></a>

## rcResetHeightfield

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 967 · prototype

```
void rcResetHeightfield(rcHeightfield & hf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485544)

Комментарий исходника

```
Resets all spans of heightfield.
@ingroup recast
@param[in,out]	hf		The heightfield to reset.
@param[in]		bmin	The minimum bounds of the field's AABB. [(x, y, z)] [Units: wu]
@param[in]		bmax	The maximum bounds of the field's AABB. [(x, y, z)] [Units: wu]
@param[in,out]	hf		The heightfield toreset.
```

<a id="sym-1486547"></a>

## rcMarkWalkableTriangles

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 980 · prototype

```
void rcMarkWalkableTriangles(rcContext * ctx,const rcReal walkableSlopeAngle,const rcReal * verts,int nv,const int * tris,int nt,unsigned char * areas)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485547)

Комментарий исходника

```
Sets the area id of all triangles with a slope below the specified value
to #RC_WALKABLE_AREA.
@ingroup recast
@param[in,out]	ctx					The build context to use during the operation.
@param[in]		walkableSlopeAngle	The maximum slope that is considered walkable.
[Limits: 0 <= value < 90] [Units: Degrees]
@param[in]		verts				The vertices. [(x, y, z) * @p nv]
@param[in]		nv					The number of vertices.
@param[in]		tris				The triangle vertex indices. [(vertA, vertB, vertC) * @p nt]
@param[in]		nt					The number of triangles.
@param[out]	areas				The triangle area ids. [Length: >= @p nt]
```

<a id="sym-1486548"></a>

## rcMarkWalkableTrianglesCos

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 994 · prototype

```
void rcMarkWalkableTrianglesCos(rcContext * ctx,const rcReal walkableSlopeCos,const rcReal * verts,int nv,const int * tris,int nt,unsigned char * areas)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485548)

Комментарий исходника

```
Sets the area id of all triangles with a slope below the specified value
to #RC_WALKABLE_AREA.
@ingroup recast
@param[in,out]	ctx					The build context to use during the operation.
@param[in]		walkableSlopeCos	The cosine of maximum slope that is considered walkable.
[Limits: 0 <= value < 1]
@param[in]		verts				The vertices. [(x, y, z) * @p nv]
@param[in]		nv					The number of vertices.
@param[in]		tris				The triangle vertex indices. [(vertA, vertB, vertC) * @p nt]
@param[in]		nt					The number of triangles.
@param[out]	areas				The triangle area ids. [Length: >= @p nt]
```

<a id="sym-1486549"></a>

## rcApplyAreaToTriangles

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1005 · prototype

```
void rcApplyAreaToTriangles(unsigned char * areas,const int nt,const unsigned char areaId)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485549)

Комментарий исходника

```
@UE BEGIN
Replaces all RC_WALKABLE_AREA triangles with a area id.
@ingroup recast
@param[in,out]	areas				The triangle area ids. [Length: >= @p nt]
@param[in]		nt					The number of triangles.
@param[in]		areaId				The area id to assign instead of RC_WALKABLE_AREA.
@par
Used to apply an area id to all walkable triangles. Only replaces RC_WALKABLE_AREA, leaving other area ids unchanged.
```

<a id="sym-1486550"></a>

## rcClearUnwalkableTriangles

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1018 · prototype

```
void rcClearUnwalkableTriangles(rcContext * ctx,const rcReal walkableSlopeAngle,const rcReal * verts,int nv,const int * tris,int nt,unsigned char * areas)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485550)

Комментарий исходника

```
Sets the area id of all triangles with a slope greater than or equal to the specified value to #RC_NULL_AREA.
@ingroup recast
@param[in,out]	ctx					The build context to use during the operation.
@param[in]		walkableSlopeAngle	The maximum slope that is considered walkable.
[Limits: 0 <= value < 90] [Units: Degrees]
@param[in]		verts				The vertices. [(x, y, z) * @p nv]
@param[in]		nv					The number of vertices.
@param[in]		tris				The triangle vertex indices. [(vertA, vertB, vertC) * @p nt]
@param[in]		nt					The number of triangles.
@param[out]	areas				The triangle area ids. [Length: >= @p nt]
```

<a id="sym-1486551"></a>

## rcAddSpan

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1033 · prototype

```
void rcAddSpan(rcContext * ctx,rcHeightfield & hf,const int x,const int y,const unsigned short smin,const unsigned short smax,const unsigned char area,const int flagMergeThr)
```

Комментарий исходника

```
Adds a span to the specified heightfield.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in,out]	hf				An initialized heightfield.
@param[in]		x				The width index where the span is to be added.
[Limits: 0 <= value < rcHeightfield::width]
@param[in]		y				The height index where the span is to be added.
[Limits: 0 <= value < rcHeightfield::height]
@param[in]		smin			The minimum height of the span. [Limit: < @p smax] [Units: vx]
@param[in]		smax			The maximum height of the span. [Limit: <= #RC_SPAN_MAX_HEIGHT] [Units: vx]
@param[in]		area			The area id of the span. [Limit: <= #RC_WALKABLE_AREA)
@param[in]		flagMergeThr	The merge theshold. [Limit: >= 0] [Units: vx]
```

<a id="sym-1486552"></a>

## rcAddSpans

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1037 · prototype

```
void rcAddSpans(rcContext * ctx,rcHeightfield & hf,const int flagMergeThr,const rcSpanCache * cachedSpans,const int nspans)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485674)

<a id="sym-1486553"></a>

## rcCountSpans

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1040 · prototype

```
int rcCountSpans(rcContext * ctx,rcHeightfield & hf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485675)

<a id="sym-1486554"></a>

## rcCacheSpans

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1041 · prototype

```
void rcCacheSpans(rcContext * ctx,rcHeightfield & hf,rcSpanCache * cachedSpans)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485676)

<a id="sym-1486555"></a>

## rcRasterizeTriangle

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1055 · prototype

```
void rcRasterizeTriangle(rcContext * ctx,const rcReal * v0,const rcReal * v1,const rcReal * v2,const unsigned char area,rcHeightfield & solid,const int flagMergeThr=1,const int rasterizationFlags=0,const int * rasterizationMasks=nullptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485694)

Комментарий исходника

```
Rasterizes a triangle into the specified heightfield.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in]		v0				Triangle vertex 0 [(x, y, z)]
@param[in]		v1				Triangle vertex 1 [(x, y, z)]
@param[in]		v2				Triangle vertex 2 [(x, y, z)]
@param[in]		area			The area id of the triangle. [Limit: <= #RC_WALKABLE_AREA]
@param[in,out]	solid			An initialized heightfield.
@param[in]		flagMergeThr	The distance where the walkable flag is favored over the non-walkable flag.
[Limit: >= 0] [Units: vx]
@param[in]     rtzFlags		Flags to change the rasterization behavior			//UE
@param[in]     rtzMasks		Mask for the rasterization flags [Size: hf.w*hf.h]	//UE
```

<a id="sym-1486556"></a>

## rcRasterizeTriangles

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1075 · prototype

```
void rcRasterizeTriangles(rcContext * ctx,const rcReal * verts,const int nv,const int * tris,const unsigned char * areas,const int nt,rcHeightfield & solid,const int flagMergeThr=1,const int rasterizationFlags=0,const int * rasterizationMasks=nullptr,const rcReal * vertsbmin=nullptr,const rcReal * vertsbmax=nullptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485695)

Комментарий исходника

```
Rasterizes an indexed triangle mesh into the specified heightfield.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in]		verts			The vertices. [(x, y, z) * @p nv]
@param[in]		nv				The number of vertices.
@param[in]		tris			The triangle indices. [(vertA, vertB, vertC) * @p nt]
@param[in]		areas			The area id's of the triangles. [Limit: <= #RC_WALKABLE_AREA] [Size: @p nt]
@param[in]		nt				The number of triangles.
@param[in,out]	solid			An initialized heightfield.
@param[in]		flagMergeThr	The distance where the walkable flag is favored over the non-walkable flag.
[Limit: >= 0] [Units: vx]
@param[in]     rtzFlags		Flags to change the rasterization behavior			//UE
@param[in]     rtzMasks		Mask for the rasterization flags [Size: hf.w*hf.h]	//UE
@param[in]     vertsbmin		Min location of the bounding box of verts [(x, y, z)] //UE
@param[in]     vertsbmax		Max location of the bounding box of verts [(x, y, z)] //UE
```

<a id="sym-1486557"></a>

## rcRasterizeTriangles

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1096 · prototype

```
void rcRasterizeTriangles(rcContext * ctx,const rcReal * verts,const int nv,const unsigned short * tris,const unsigned char * areas,const int nt,rcHeightfield & solid,const int flagMergeThr=1,const int rasterizationFlags=0,const int * rasterizationMasks=nullptr,const rcReal * vertsbmin=nullptr,const rcReal * vertsbmax=nullptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485696)

Комментарий исходника

```
Rasterizes an indexed triangle mesh into the specified heightfield.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in]		verts			The vertices. [(x, y, z) * @p nv]
@param[in]		nv				The number of vertices.
@param[in]		tris			The triangle indices. [(vertA, vertB, vertC) * @p nt]
@param[in]		areas			The area id's of the triangles. [Limit: <= #RC_WALKABLE_AREA] [Size: @p nt]
@param[in]		nt				The number of triangles.
@param[in,out]	solid			An initialized heightfield.
@param[in]		flagMergeThr	The distance where the walkable flag is favored over the non-walkable flag.
[Limit: >= 0] [Units: vx]
@param[in]     rtzFlags		Flags to change the rasterization behavior			//UE
@param[in]     rtzMasks		Mask for the rasterization flags [Size: hf.w*hf.h]	//UE
@param[in]     vertsbmin		Min location of the bounding box of verts [(x, y, z)] //UE
@param[in]     vertsbmax		Max location of the bounding box of verts [(x, y, z)] //UE
```

<a id="sym-1486558"></a>

## rcRasterizeTriangles

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1115 · prototype

```
void rcRasterizeTriangles(rcContext * ctx,const rcReal * verts,const unsigned char * areas,const int nt,rcHeightfield & solid,const int flagMergeThr=1,const int rasterizationFlags=0,const int * rasterizationMasks=nullptr,const rcReal * vertsbmin=nullptr,const rcReal * vertsbmax=nullptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485697)

Комментарий исходника

```
Rasterizes triangles into the specified heightfield.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in]		verts			The triangle vertices. [(ax, ay, az, bx, by, bz, cx, by, cx) * @p nt]
@param[in]		areas			The area id's of the triangles. [Limit: <= #RC_WALKABLE_AREA] [Size: @p nt]
@param[in]		nt				The number of triangles.
@param[in,out]	solid			An initialized heightfield.
@param[in]		flagMergeThr	The distance where the walkable flag is favored over the non-walkable flag.
[Limit: >= 0] [Units: vx]
@param[in]     rtzFlags		Flags to change the rasterization behavior			//UE
@param[in]     rtzMasks		Mask for the rasterization flags [Size: hf.w*hf.h]	//UE
@param[in]     vertsbmin		Min location of the bounding box of verts [(x, y, z)] //UE
@param[in]     vertsbmax		Max location of the bounding box of verts [(x, y, z)] //UE
```

<a id="sym-1486559"></a>

## rcFilterLowHangingWalkableObstacles

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1126 · prototype

```
void rcFilterLowHangingWalkableObstacles(rcContext * ctx,const int walkableClimb,rcHeightfield & solid)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485590)

Комментарий исходника

```
Marks non-walkable spans as walkable if their maximum is within @p walkableClimp of a walkable neighbor.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in]		walkableClimb	Maximum ledge height that is considered to still be traversable.
[Limit: >=0] [Units: vx]
@param[in,out]	solid			A fully built heightfield.  (All spans have been added.)
```

<a id="sym-1486560"></a>

## rcFilterLedgeSpans

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1140 · prototype

```
void rcFilterLedgeSpans(rcContext * ctx,const int walkableHeight,const int walkableClimb,const rcNeighborSlopeFilterMode neighborSlopeFilterMode,const rcReal maxStepFromWalkableSlope,const rcReal ch,const int yStart,const int maxYProcess,rcHeightfield & solid)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485593)

Комментарий исходника

```
Marks spans that are ledges as not-walkable, by a number of y coords at a time.
@ingroup recast
@param[in,out]	ctx							The build context to use during the operation.
@param[in]		walkableHeight				Minimum floor to 'ceiling' height that will still allow the floor area to
be considered walkable. [Limit: >= 3] [Units: vx]
@param[in]		walkableClimb				Maximum ledge height that is considered to still be traversable. [Limit: >=0] [Units: vx]
@param[in]		neighborSlopeFilterMode		Change the way neighbors slope filtering is done. //UE
@param[in]		maxStepFromWalkableSlope	Maximum step height in relation to cs and the walkable angle. [Limit: >= 0] [Units: wu] //UE
@param[in]		ch							Cell height. [Limit: >= 0] [Units: wu] //UE
@param[in,out]	solid						A fully built heightfield.  (All spans have been added.)
@param[in]		yStart						y coord to start at
@param[in]		maxYProcess					Max y coords to process (yStart + maxYProcess can be more than solid.height and will be capped to solid.height)
```

<a id="sym-1486561"></a>

## rcFilterLedgeSpans

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1153 · prototype

```
void rcFilterLedgeSpans(rcContext * ctx,const int walkableHeight,const int walkableClimb,const rcNeighborSlopeFilterMode neighborSlopeFilterMode,const rcReal maxStepFromWalkableSlope,const rcReal ch,rcHeightfield & solid)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485592)

Комментарий исходника

```
Marks spans that are ledges as not-walkable.
@ingroup recast
@param[in,out]	ctx							The build context to use during the operation.
@param[in]		walkableHeight				Minimum floor to 'ceiling' height that will still allow the floor area to
be considered walkable. [Limit: >= 3] [Units: vx]
@param[in]		walkableClimb				Maximum ledge height that is considered to still be traversable. [Limit: >=0] [Units: vx]
@param[in]		neighborSlopeFilterMode		Change the way neighbors slope filtering is done. //UE
@param[in]		maxStepFromWalkableSlope	Maximum step height in relation to cs and the walkable angle. [Limit: >= 0] [Units: wu] //UE
@param[in]		ch							Cell height. [Limit: >= 0] [Units: wu] //UE
@param[in,out]	solid						A fully built heightfield.  (All spans have been added.)
```

<a id="sym-1486562"></a>

## rcFilterWalkableLowHeightSpans

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1162 · prototype

```
void rcFilterWalkableLowHeightSpans(rcContext * ctx,int walkableHeight,rcHeightfield & solid)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485594)

Комментарий исходника

```
Marks walkable spans as not walkable if the clearance above the span is less than the specified height.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in]		walkableHeight	Minimum floor to 'ceiling' height that will still allow the floor area to
be considered walkable. [Limit: >= 3] [Units: vx]
@param[in,out]	solid			A fully built heightfield.  (All spans have been added.)
```

<a id="sym-1486563"></a>

## rcFilterWalkableLowHeightSpansSequences

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1163 · prototype

```
void rcFilterWalkableLowHeightSpansSequences(rcContext * ctx,int walkableHeight,rcHeightfield & solid)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485595)

<a id="sym-1486564"></a>

## rcGetHeightFieldSpanCount

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1170 · prototype

```
int rcGetHeightFieldSpanCount(rcContext * ctx,rcHeightfield & hf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485551)

Комментарий исходника

```
Returns the number of spans contained in the specified heightfield.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		hf		An initialized heightfield.
@returns The number of spans in the heightfield.
```

<a id="sym-1486565"></a>

## rcBuildCompactHeightfield

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1187 · prototype

```
bool rcBuildCompactHeightfield(rcContext * ctx,const int walkableHeight,const int walkableClimb,rcHeightfield & hf,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485552)

Комментарий исходника

```
Builds a compact heightfield representing open space, from a heightfield representing solid space.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in]		walkableHeight	Minimum floor to 'ceiling' height that will still allow the floor area
to be considered walkable. [Limit: >= 3] [Units: vx]
@param[in]		walkableClimb	Maximum ledge height that is considered to still be traversable.
[Limit: >=0] [Units: vx]
@param[in]		hf				The heightfield to be compacted.
@param[out]	chf				The resulting compact heightfield. (Must be pre-allocated.)
@returns True if the operation completed successfully.
```

<a id="sym-1486566"></a>

## rcErodeWalkableArea

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1196 · prototype

```
bool rcErodeWalkableArea(rcContext * ctx,int radius,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485561)

Комментарий исходника

```
Erodes the walkable area within the heightfield by the specified radius.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		radius	The radius of erosion. [Limits: 0 < value < 255] [Units: vx]
@param[in,out]	chf		The populated compact heightfield to erode.
@returns True if the operation completed successfully.
```

<a id="sym-1486567"></a>

## rcErodeWalkableAndLowAreas

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1208 · prototype

```
bool rcErodeWalkableAndLowAreas(rcContext * ctx,int radius,unsigned int height,unsigned char areaId,unsigned char filterFlags,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485565)

Комментарий исходника

```
Erodes the walkable area within the heightfield by the specified radius.
Additionally, it will mark all spans that are too low (rcMarkLowAreas)
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		radius	The radius of erosion. [Limits: 0 < value < 255] [Units: vx]
@param[in]		height	Height threshold [Units: vx]
@param[in]		areaId	The area id to apply [Limit: <= @RC_WALKABLE_AREA]
@param[in]		filterFlags	See: rcFilterLowAreaFlags
@param[in,out]	chf		The populated compact heightfield to erode.
@returns True if the operation completed successfully.
```

<a id="sym-1486568"></a>

## rcMedianFilterWalkableArea

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1217 · prototype

```
bool rcMedianFilterWalkableArea(rcContext * ctx,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485567)

Комментарий исходника

```
Applies a median filter to walkable area types (based on area id), removing noise.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in,out]	chf		A populated compact heightfield.
@returns True if the operation completed successfully.
```

<a id="sym-1486569"></a>

## rcMarkLowAreas

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1226 · prototype

```
bool rcMarkLowAreas(rcContext * ctx,unsigned int height,unsigned char areaId,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485568)

Комментарий исходника

```
Marks all spans that have insufficient free space above
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in,out]	chf		A populated compact heightfield.
@param[in]		height	Height threshold [Units: vx]
@param[in]		areaId	The area id to apply [Limit: <= @RC_WALKABLE_AREA]
@returns True if the operation completed successfully.
```

<a id="sym-1486570"></a>

## rcMarkBoxArea

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1235 · prototype

```
void rcMarkBoxArea(rcContext * ctx,const rcReal * bmin,const rcReal * bmax,unsigned char areaId,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485569)

Комментарий исходника

```
Applies an area id to all spans within the specified bounding box. (AABB)
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		bmin	The minimum of the bounding box. [(x, y, z)]
@param[in]		bmax	The maximum of the bounding box. [(x, y, z)]
@param[in]		areaId	The area id to apply. [Limit: <= #RC_WALKABLE_AREA]
@param[in,out]	chf		A populated compact heightfield.
```

<a id="sym-1486571"></a>

## rcMarkConvexPolyArea

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1247 · prototype

```
void rcMarkConvexPolyArea(rcContext * ctx,const rcReal * verts,const int nverts,const rcReal hmin,const rcReal hmax,unsigned char areaId,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485571)

Комментарий исходника

```
Applies the area id to the all spans within the specified convex polygon.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		verts	The vertices of the polygon [Fomr: (x, y, z) * @p nverts]
@param[in]		nverts	The number of vertices in the polygon.
@param[in]		hmin	The height of the base of the polygon.
@param[in]		hmax	The height of the top of the polygon.
@param[in]		areaId	The area id to apply. [Limit: <= #RC_WALKABLE_AREA]
@param[in,out]	chf		A populated compact heightfield.
```

<a id="sym-1486572"></a>

## rcOffsetPoly

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1258 · prototype

```
int rcOffsetPoly(const rcReal * verts,const int nverts,const rcReal offset,rcReal * outVerts,const int maxOutVerts)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485572)

Комментарий исходника

```
Helper function to offset voncex polygons for rcMarkConvexPolyArea.
@ingroup recast
@param[in]		verts		The vertices of the polygon [Form: (x, y, z) * @p nverts]
@param[in]		nverts		The number of vertices in the polygon.
@param[out]	outVerts	The offset vertices (should hold up to 2 * @p nverts) [Form: (x, y, z) * return value]
@param[in]		maxOutVerts	The max number of vertices that can be stored to @p outVerts.
@returns Number of vertices in the offset polygon or 0 if too few vertices in @p outVerts.
```

<a id="sym-1486573"></a>

## rcMarkCylinderArea

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1269 · prototype

```
void rcMarkCylinderArea(rcContext * ctx,const rcReal * pos,const rcReal r,const rcReal h,unsigned char areaId,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485573)

Комментарий исходника

```
Applies the area id to all spans within the specified cylinder.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		pos		The center of the base of the cylinder. [Form: (x, y, z)]
@param[in]		r		The radius of the cylinder.
@param[in]		h		The height of the cylinder.
@param[in]		areaId	The area id to apply. [Limit: <= #RC_WALKABLE_AREA]
@param[in,out]	chf	A populated compact heightfield.
```

<a id="sym-1486574"></a>

## rcReplaceBoxArea

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1280 · prototype

```
void rcReplaceBoxArea(rcContext * ctx,const rcReal * bmin,const rcReal * bmax,unsigned char areaId,unsigned char filterAreaId,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485574)

Комментарий исходника

```
Replaces an area id in spans with matching filter area within the specified bounding box. (AABB)
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		bmin	The minimum of the bounding box. [(x, y, z)]
@param[in]		bmax	The maximum of the bounding box. [(x, y, z)]
@param[in]		areaId	The area id to apply. [Limit: <= #RC_WALKABLE_AREA]
@param[in,out]	chf		A populated compact heightfield.
```

<a id="sym-1486575"></a>

## rcReplaceConvexPolyArea

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1293 · prototype

```
void rcReplaceConvexPolyArea(rcContext * ctx,const rcReal * verts,const int nverts,const rcReal hmin,const rcReal hmax,unsigned char areaId,unsigned char filterAreaId,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485575)

Комментарий исходника

```
Replaces an area id in spans with matching filter area within the specified convex polygon.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		verts	The vertices of the polygon [Fomr: (x, y, z) * @p nverts]
@param[in]		nverts	The number of vertices in the polygon.
@param[in]		hmin	The height of the base of the polygon.
@param[in]		hmax	The height of the top of the polygon.
@param[in]		areaId	The area id to apply. [Limit: <= #RC_WALKABLE_AREA]
@param[in,out]	chf		A populated compact heightfield.
```

<a id="sym-1486576"></a>

## rcReplaceCylinderArea

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1305 · prototype

```
void rcReplaceCylinderArea(rcContext * ctx,const rcReal * pos,const rcReal r,const rcReal h,unsigned char areaId,unsigned char filterAreaId,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485576)

Комментарий исходника

```
Replaces an area id in spans with matching filter area within the specified cylinder.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		pos		The center of the base of the cylinder. [Form: (x, y, z)]
@param[in]		r		The radius of the cylinder.
@param[in]		h		The height of the cylinder.
@param[in]		areaId	The area id to apply. [Limit: <= #RC_WALKABLE_AREA]
@param[in,out]	chf	A populated compact heightfield.
```

<a id="sym-1486577"></a>

## rcBuildDistanceField

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1314 · prototype

```
bool rcBuildDistanceField(rcContext * ctx,rcCompactHeightfield & chf)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485712)

Комментарий исходника

```
Builds the distance field for the specified compact heightfield.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in,out]	chf		A populated compact heightfield.
@returns True if the operation completed successfully.
```

<a id="sym-1486578"></a>

## rcBuildRegions

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1327 · prototype

```
bool rcBuildRegions(rcContext * ctx,rcCompactHeightfield & chf,const int borderSize,const int minRegionArea,const int mergeRegionArea)
```

Комментарий исходника

```
Builds region data for the heightfield using watershed partitioning.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in,out]	chf				A populated compact heightfield.
@param[in]		borderSize		The size of the non-navigable border around the heightfield.
[Limit: >=0] [Units: vx]
@param[in]		minRegionArea	The minimum number of cells allowed to form isolated island areas.
[Limit: >=0] [Units: vx].
@param[in]		mergeRegionArea		Any regions with a span count smaller than this value will, if possible,
be merged with larger regions. [Limit: >=0] [Units: vx]
@returns True if the operation completed successfully.
```

<a id="sym-1486579"></a>

## rcBuildRegionsMonotone

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1341 · prototype

```
bool rcBuildRegionsMonotone(rcContext * ctx,rcCompactHeightfield & chf,const rcBorderSize borderSize,const int minRegionArea,const int mergeRegionArea)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485715)

Комментарий исходника

```
Builds region data for the heightfield using simple monotone partitioning.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in,out]	chf				A populated compact heightfield.
@param[in]		borderSize		The size of the non-navigable border around the heightfield.
[Limit: >=0] [Units: vx]
@param[in]		minRegionArea	The minimum number of cells allowed to form isolated island areas.
[Limit: >=0] [Units: vx].
@param[in]		mergeRegionArea	Any regions with a span count smaller than this value will, if possible,
be merged with larger regions. [Limit: >=0] [Units: vx]
@returns True if the operation completed successfully.
```

<a id="sym-1486580"></a>

## rcBuildRegionsChunky

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1356 · prototype

```
bool rcBuildRegionsChunky(rcContext * ctx,rcCompactHeightfield & chf,const rcBorderSize borderSize,const int minRegionArea,const int mergeRegionArea,const int chunkSize)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485716)

Комментарий исходника

```
Builds region data for the heightfield using simple monotone partitioning.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in,out]	chf				A populated compact heightfield.
@param[in]		borderSize		The size of the non-navigable border around the heightfield.
[Limit: >=0] [Units: vx]
@param[in]		minRegionArea	The minimum number of cells allowed to form isolated island areas.
[Limit: >=0] [Units: vx].
@param[in]		mergeRegionArea	Any regions with a span count smaller than this value will, if possible,
be merged with larger regions. [Limit: >=0] [Units: vx]
@param[in]		chunkSize		Size of subregion [Units: vx]
@returns True if the operation completed successfully.
```

<a id="sym-1486581"></a>

## rcSetCon

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1364 · function

```
void rcSetCon(rcCompactSpan & s,int dir,int i)
```

AST · строки 1364–1369

```
1366 Объявляет — const unsigned int shift = (unsigned int)dir * 8;
1367 Объявляет — unsigned int con = s.con;
1368 Записывает в s.con значение (con & ~(0xff << shift)) | (((unsigned int)i & 0xff) << shift)
```

<a id="sym-1486582"></a>

## rcGetCon

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1376 · function

```
int rcGetCon(const rcCompactSpan & s,int dir)
```

AST · строки 1376–1380

```
1378 Объявляет — const unsigned int shift = (unsigned int)dir * 8;
1379 Возвращает (s.con >> shift) & 0xff
```

<a id="sym-1486583"></a>

## rcGetDirOffsetX

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1386 · function

```
int rcGetDirOffsetX(int dir)
```

AST · строки 1386–1390

```
1388 Объявляет — const int offset[4] = { -1, 0, 1, 0, };
1389 Возвращает offset[dir&0x03]
```

<a id="sym-1486584"></a>

## rcGetDirOffsetY

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1396 · function

```
int rcGetDirOffsetY(int dir)
```

AST · строки 1396–1400

```
1398 Объявляет — const int offset[4] = { 0, 1, 0, -1 };
1399 Возвращает offset[dir&0x03]
```

<a id="sym-1486585"></a>

## rcBuildHeightfieldLayers

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1419 · prototype

```
bool rcBuildHeightfieldLayers(rcContext * ctx,rcCompactHeightfield & chf,const rcBorderSize borderSize,const int walkableHeight,rcHeightfieldLayerSet & lset)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485609)

Комментарий исходника

```
Builds a layer set from the specified compact heightfield.
@ingroup recast
@param[in,out]	ctx			The build context to use during the operation.
@param[in]		chf			A fully built compact heightfield.
@param[in]		borderSize	The size of the non-navigable border around the heightfield. [Limit: >=0]
[Units: vx]
@param[in]		walkableHeight	Minimum floor to 'ceiling' height that will still allow the floor area
to be considered walkable. [Limit: >= 3] [Units: vx]
@param[out]	lset		The resulting layer set. (Must be pre-allocated.)
@returns True if the operation completed successfully.
```

<a id="sym-1486586"></a>

## rcBuildHeightfieldLayersMonotone

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1433 · prototype

```
bool rcBuildHeightfieldLayersMonotone(rcContext * ctx,rcCompactHeightfield & chf,const rcBorderSize borderSize,const int walkableHeight,rcHeightfieldLayerSet & lset)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485603)

Комментарий исходника

```
Builds a layer set from the specified compact heightfield.
@ingroup recast
@param[in,out]	ctx			The build context to use during the operation.
@param[in]		chf			A fully built compact heightfield.
@param[in]		borderSize	The size of the non-navigable border around the heightfield. [Limit: >=0]
[Units: vx]
@param[in]		walkableHeight	Minimum floor to 'ceiling' height that will still allow the floor area
to be considered walkable. [Limit: >= 3] [Units: vx]
@param[out]	lset		The resulting layer set. (Must be pre-allocated.)
@returns True if the operation completed successfully.
```

<a id="sym-1486587"></a>

## rcBuildHeightfieldLayersChunky

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1448 · prototype

```
bool rcBuildHeightfieldLayersChunky(rcContext * ctx,rcCompactHeightfield & chf,const rcBorderSize borderSize,const int walkableHeight,const int chunkSize,rcHeightfieldLayerSet & lset)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485604)

Комментарий исходника

```
Builds a layer set from the specified compact heightfield.
@ingroup recast
@param[in,out]	ctx			The build context to use during the operation.
@param[in]		chf			A fully built compact heightfield.
@param[in]		borderSize	The size of the non-navigable border around the heightfield. [Limit: >=0]
[Units: vx]
@param[in]		walkableHeight	Minimum floor to 'ceiling' height that will still allow the floor area
to be considered walkable. [Limit: >= 3] [Units: vx]
@param[in]		chunkSize	Size of chunk of subregion [Units: vx]
@param[out]	lset		The resulting layer set. (Must be pre-allocated.)
@returns True if the operation completed successfully.
```

<a id="sym-1486588"></a>

## rcBuildContours

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1466 · prototype

```
bool rcBuildContours(rcContext * ctx,rcCompactHeightfield & chf,const rcReal maxError,const int maxEdgeLen,rcContourSet & cset,const int flags=RC_CONTOUR_TESS_WALL_EDGES)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485586)

Комментарий исходника

```
Builds a contour set from the region outlines in the provided compact heightfield.
@ingroup recast
@param[in,out]	ctx			The build context to use during the operation.
@param[in]		chf			A fully built compact heightfield.
@param[in]		maxError	The maximum distance a simplfied contour's border edges should deviate
the original raw contour. [Limit: >=0] [Units: wu]
@param[in]		maxEdgeLen	The maximum allowed length for contour edges along the border of the mesh.
[Limit: >=0] [Units: vx]
@param[out]	cset		The resulting contour set. (Must be pre-allocated.)
@param[in]		buildFlags	The build flags. (See: #rcBuildContoursFlags)
@returns True if the operation completed successfully.
```

<a id="sym-1486589"></a>

## rcBuildClusters

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1477 · prototype

```
bool rcBuildClusters(rcContext * ctx,rcContourSet & cset,rcClusterSet & clusters)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485589)

Комментарий исходника

```
Builds a cluster set from contours
@ingroup recast
@param[in,out]	ctx			The build context to use during the operation
@param[in]		cset		Contour set
@param[out]		clusters	Resulting cluster set
```

<a id="sym-1486590"></a>

## rcBuildPolyMesh

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1489 · prototype

```
bool rcBuildPolyMesh(rcContext * ctx,rcContourSet & cset,const int nvp,rcPolyMesh & mesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485636)

Комментарий исходника

```
Builds a polygon mesh from the provided contours.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		cset	A fully built contour set.
@param[in]		nvp		The maximum number of vertices allowed for polygons generated during the
contour to polygon conversion process. [Limit: >= 3]
@param[out]	mesh	The resulting polygon mesh. (Must be re-allocated.)
@returns True if the operation completed successfully.
```

<a id="sym-1486591"></a>

## rcMergePolyMeshes

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1498 · prototype

```
bool rcMergePolyMeshes(rcContext * ctx,rcPolyMesh ** meshes,const int nmeshes,rcPolyMesh & mesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485637)

Комментарий исходника

```
Merges multiple polygon meshes into a single mesh.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		meshes	An array of polygon meshes to merge. [Size: @p nmeshes]
@param[in]		nmeshes	The number of polygon meshes in the meshes array.
@param[in]		mesh	The resulting polygon mesh. (Must be pre-allocated.)
@returns True if the operation completed successfully.
```

<a id="sym-1486592"></a>

## rcBuildPolyMeshDetail

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1510 · prototype

```
bool rcBuildPolyMeshDetail(rcContext * ctx,const rcPolyMesh & mesh,const rcCompactHeightfield & chf,const rcReal sampleDist,const rcReal sampleMaxError,rcPolyMeshDetail & dmesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485665)

Комментарий исходника

```
Builds a detail mesh from the provided polygon mesh.
@ingroup recast
@param[in,out]	ctx				The build context to use during the operation.
@param[in]		mesh			A fully built polygon mesh.
@param[in]		chf				The compact heightfield used to build the polygon mesh.
@param[in]		sampleDist		Sets the distance to use when samping the heightfield. [Limit: >=0] [Units: wu]
@param[in]		sampleMaxError	The maximum distance the detail mesh surface should deviate from
heightfield data. [Limit: >=0] [Units: wu]
@param[out]	dmesh			The resulting detail mesh.  (Must be pre-allocated.)
@returns True if the operation completed successfully.
```

<a id="sym-1486593"></a>

## rcCopyPolyMesh

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1520 · prototype

```
bool rcCopyPolyMesh(rcContext * ctx,const rcPolyMesh & src,rcPolyMesh & dst)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485638)

Комментарий исходника

```
Copies the poly mesh data from src to dst.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		src		The source mesh to copy from.
@param[out]	dst		The resulting detail mesh. (Must be pre-allocated, must be empty mesh.)
@returns True if the operation completed successfully.
```

<a id="sym-1486594"></a>

## rcMergePolyMeshDetails

Source/Runtime/Navmesh/Public/Recast/Recast.h, строка 1529 · prototype

```
bool rcMergePolyMeshDetails(rcContext * ctx,rcPolyMeshDetail ** meshes,const int nmeshes,rcPolyMeshDetail & mesh)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485666)

Комментарий исходника

```
Merges multiple detail meshes into a single detail mesh.
@ingroup recast
@param[in,out]	ctx		The build context to use during the operation.
@param[in]		meshes	An array of detail meshes to merge. [Size: @p nmeshes]
@param[in]		nmeshes	The number of detail meshes in the meshes array.
@param[out]	mesh	The resulting detail mesh. (Must be pre-allocated.)
@returns True if the operation completed successfully.
```

<a id="sym-1486595"></a>

## rcAllocSetCustom

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 50 · prototype

```
void rcAllocSetCustom(rcAllocFunc * allocFunc,rcFreeFunc * freeFunc)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485556)

Комментарий исходника

```
Sets the base custom allocation functions to be used by Recast.
@param[in]		allocFunc	The memory allocation function to be used by #rcAlloc
@param[in]		freeFunc	The memory de-allocation function to be used by #rcFree
```

<a id="sym-1486596"></a>

## rcAlloc

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 57 · prototype

```
void * rcAlloc(int size,rcAllocHint hint)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485557)

Комментарий исходника

```
Allocates a memory block.
@param[in]		size	The size, in bytes of memory, to allocate.
@param[in]		hint	A hint to the allocator on how long the memory is expected to be in use.
@return A pointer to the beginning of the allocated memory block, or null if the allocation failed.
@see rcFree
```

<a id="sym-1486597"></a>

## rcFree

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 62 · prototype

```
void rcFree(void * ptr)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485558)

Комментарий исходника

```
Deallocates a memory block.
@param[in]		ptr		A pointer to a memory block previously allocated using #rcAlloc.
@see rcAlloc
```

<a id="sym-1486598"></a>

## rcMemCpy

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 64 · prototype

```
void rcMemCpy(void * dst,void * src,int size)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485555)

<a id="sym-1486599"></a>

## rcIntArray::rcIntArray

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 71 · prototype

```
rcIntArray::rcIntArray(const rcIntArray &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486600"></a>

## rcIntArray::operator =

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 72 · prototype

```
rcIntArray & rcIntArray::operator =(const rcIntArray &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486601"></a>

## rcIntArray::rcIntArray

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 76 · function

```
rcIntArray::rcIntArray()
```

AST · строки 76–76

```
76 Инициализирует — : m_data(0), m_size(0), m_cap(0)
76 Пустое тело функции.
```

<a id="sym-1486602"></a>

## rcIntArray::rcIntArray

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 80 · function

```
rcIntArray::rcIntArray(int n)
```

AST · строки 80–80

```
80 Инициализирует — : m_data(0), m_size(0), m_cap(0)
80 Вызывает resize(n)
```

<a id="sym-1486603"></a>

## rcIntArray::~rcIntArray

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 81 · function

```
rcIntArray::~rcIntArray()
```

Передаёт управление rcFree с аргументами m_data. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает rcFree(m_data)
```

<a id="sym-1486604"></a>

## rcIntArray::resize

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 85 · prototype

```
void rcIntArray::resize(int n)
```

[Разбор связанной реализации](symbols-1486.md#sym-1485559)

Комментарий исходника

```
Specifies the new size of the integer array.
@param[in]		n	The new size of the integer array.
```

<a id="sym-1486605"></a>

## rcIntArray::push

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 89 · function

```
void rcIntArray::push(int item)
```

AST · строки 89–89

```
89 Вызывает resize(m_size+1)
89 Записывает в m_data[m_size-1] значение item
```

<a id="sym-1486606"></a>

## rcIntArray::pop

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 93 · function

```
int rcIntArray::pop()
```

AST · строки 93–93

```
93 Если (m_size > 0)
93   Операция — m_size--
93 Возвращает m_data[m_size]
```

<a id="sym-1486607"></a>

## rcIntArray::operator []

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 98 · function

```
const int & rcIntArray::operator [](int i) const
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 98–98

```
98 Возвращает m_data[i]
```

<a id="sym-1486608"></a>

## rcIntArray::operator []

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 103 · function

```
int & rcIntArray::operator [](int i)
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 103–103

```
103 Возвращает m_data[i]
```

<a id="sym-1486609"></a>

## rcIntArray::size

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 106 · function

```
int rcIntArray::size() const
```

AST · строки 106–106

```
106 Возвращает m_size
```

<a id="sym-1486610"></a>

## rcIntArray::contains

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 109 · prototype

```
bool rcIntArray::contains(int n) const
```

[Разбор связанной реализации](symbols-1486.md#sym-1485560)

Комментарий исходника

```
@UE BEGIN: added contains()
```

<a id="sym-1486611"></a>

## rcScopedDelete::operator =

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 119 · prototype

```
T * rcScopedDelete::operator =(T * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486612"></a>

## rcScopedDelete::rcScopedDelete

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 123 · function

```
rcScopedDelete::rcScopedDelete()
```

AST · строки 123–123

```
123 Инициализирует — : ptr(0)
123 Пустое тело функции.
```

<a id="sym-1486613"></a>

## rcScopedDelete::rcScopedDelete

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 124 · function

```
rcScopedDelete::rcScopedDelete(int n)
```

AST · строки 124–124

```
124 Записывает в ptr значение (T*)rcAlloc(sizeof(T)*n, RC_ALLOC_TEMP)
124 Записывает в size значение n
```

<a id="sym-1486614"></a>

## rcScopedDelete::rcScopedDelete

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 128 · function

```
rcScopedDelete::rcScopedDelete(T * p)
```

AST · строки 128–128

```
128 Инициализирует — : ptr(p)
128 Пустое тело функции.
```

<a id="sym-1486615"></a>

## rcScopedDelete::~rcScopedDelete

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 129 · function

```
rcScopedDelete::~rcScopedDelete()
```

AST · строки 129–129

```
129 Вызывает rcFree(ptr)
129 Записывает в ptr значение 0
129 Записывает в size значение 0
```

<a id="sym-1486616"></a>

## rcScopedDelete::operator T*

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 133 · function

```
rcScopedDelete::operator T*()
```

Границы Ctags · строки 133–133

```
133 Возвращает ptr
```

<a id="sym-1486617"></a>

## rcScopedDelete::resizeGrow

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 136 · prototype

```
bool rcScopedDelete::resizeGrow(int n)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486618)

Комментарий исходника

```
UE: resize and copy existing memory (n = element count), doesn't destruct elements!
```

<a id="sym-1486618"></a>

## rcScopedDelete::resizeGrow

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 140 · function

```
bool rcScopedDelete::resizeGrow(int n)
```

AST · строки 140–152

```
142 Если (n > size)
144   Объявляет — T* newData = (T*)rcAlloc(sizeof(T) * n, RC_ALLOC_TEMP);
145   Если (n && newData)
145     Вызывает rcMemCpy(newData, ptr, sizeof(T) * size)
146   Вызывает rcFree(ptr)
147   Записывает в ptr значение newData
148   Записывает в size значение n
151 Возвращает (ptr != 0)
```

<a id="sym-1486619"></a>

## rcScopedStructArrayDelete::operator =

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 165 · prototype

```
T * rcScopedStructArrayDelete::operator =(T * p)
```

Комментарий исходника

```
on purpose made private to restrict copying
```

<a id="sym-1486620"></a>

## rcScopedStructArrayDelete::rcScopedStructArrayDelete

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 169 · function

```
rcScopedStructArrayDelete::rcScopedStructArrayDelete(const int n)
```

AST · строки 169–169

```
169 Инициализирует — : itemCount(n)
169 Записывает в ptr значение (T*)rcAlloc(sizeof(T)*n, RC_ALLOC_TEMP)
```

<a id="sym-1486621"></a>

## rcScopedStructArrayDelete::~rcScopedStructArrayDelete

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 171 · function

```
rcScopedStructArrayDelete::~rcScopedStructArrayDelete()
```

AST · строки 171–178

```
173 Цикл — for (int itemIndex = 0; itemIndex < itemCount; ++itemIndex)
175   Вызывает ptr[itemIndex].~T()
177 Вызывает rcFree(ptr)
```

<a id="sym-1486622"></a>

## rcScopedStructArrayDelete::operator T*

Source/Runtime/Navmesh/Public/Recast/RecastAlloc.h, строка 182 · function

```
rcScopedStructArrayDelete::operator T*()
```

Границы Ctags · строки 182–182

```
182 Возвращает ptr
```

<a id="sym-1486623"></a>

## FNetCommonModule::StartupModule

Source/Runtime/Net/Common/Private/Net/Common/NetCommonModule.cpp, строка 13 · function

```
void FNetCommonModule::StartupModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1486624"></a>

## FNetCommonModule::ShutdownModule

Source/Runtime/Net/Common/Private/Net/Common/NetCommonModule.cpp, строка 17 · function

```
void FNetCommonModule::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1486625"></a>

## FNetCommonModule::SupportsDynamicReloading

Source/Runtime/Net/Common/Private/Net/Common/NetCommonModule.cpp, строка 21 · function

```
bool FNetCommonModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-1486626"></a>

## IMPLEMENT_MODULE

Source/Runtime/Net/Common/Private/Net/Common/NetCommonModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FNetCommonModule,NetCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1486627"></a>

## FPacketBufferView::FPacketBufferView

Source/Runtime/Net/Common/Public/Net/Common/Packets/PacketView.h, строка 24 · function

```
FPacketBufferView::FPacketBufferView(uint8 * InData,int32 MaxBufferSize)
```

AST · строки 24–27

```
25 Инициализирует — : Buffer(MakeArrayView<uint8>(InData, MaxBufferSize))
26 Пустое тело функции.
```

<a id="sym-1486628"></a>

## FPacketDataView::FPacketDataView

Source/Runtime/Net/Common/Public/Net/Common/Packets/PacketView.h, строка 66 · function

```
FPacketDataView::FPacketDataView(const uint8 * InData,int32 InCountBits,ECountUnits::BitType)
```

AST · строки 66–70

```
67 Инициализирует — : Data(MakeArrayView(InData, FMath::DivideAndRoundUp(InCountBits, 8))) , CountBits(InCountBits)
69 Пустое тело функции.
```

<a id="sym-1486629"></a>

## FPacketDataView::FPacketDataView

Source/Runtime/Net/Common/Public/Net/Common/Packets/PacketView.h, строка 79 · function

```
FPacketDataView::FPacketDataView(const uint8 * InData,int32 InCountBytes,ECountUnits::ByteType)
```

AST · строки 79–83

```
80 Инициализирует — : Data(MakeArrayView(InData, InCountBytes)) , CountBits(InCountBytes * 8)
82 Пустое тело функции.
```

<a id="sym-1486630"></a>

## FPacketDataView::GetData

Source/Runtime/Net/Common/Public/Net/Common/Packets/PacketView.h, строка 85 · function

```
const uint8 * FPacketDataView::GetData() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Data.GetData()
```

<a id="sym-1486631"></a>

## FPacketDataView::GetMutableData

Source/Runtime/Net/Common/Public/Net/Common/Packets/PacketView.h, строка 91 · function

```
uint8 * FPacketDataView::GetMutableData() const
```

AST · строки 91–94

```
93 Возвращает const_cast<uint8*>(Data.GetData())
```

<a id="sym-1486632"></a>

## FPacketDataView::NumBits

Source/Runtime/Net/Common/Public/Net/Common/Packets/PacketView.h, строка 96 · function

```
int32 FPacketDataView::NumBits() const
```

AST · строки 96–99

```
98 Возвращает CountBits
```

<a id="sym-1486633"></a>

## FPacketDataView::NumBytes

Source/Runtime/Net/Common/Public/Net/Common/Packets/PacketView.h, строка 101 · function

```
int32 FPacketDataView::NumBytes() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает Data.Num()
```

<a id="sym-1486634"></a>

## FNetAnalyticsDataConfig::GENERATED_USTRUCT_BODY

Source/Runtime/Net/Core/Classes/Net/Core/Analytics/NetAnalyticsAggregatorConfig.h, строка 18 · prototype

```
FNetAnalyticsDataConfig::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1486635"></a>

## UNetAnalyticsAggregatorConfig::OverridePerObjectConfigSection

Source/Runtime/Net/Core/Classes/Net/Core/Analytics/NetAnalyticsAggregatorConfig.h, строка 38 · prototype

```
void UNetAnalyticsAggregatorConfig::OverridePerObjectConfigSection(FString & SectionName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486709)

<a id="sym-1486636"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 41 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetFastTArray,UE_FAST_ARRAY_RUNTIME_LOG_LEVEL,UE_FAST_ARRAY_COMPILE_LOG_LEVEL)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1486637"></a>

## TFastArrayTypeHelper::CGetFastArrayItemTypeFuncable::Requires

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 237 · prototype

```
decltype(FastArray->GetFastArrayItemTypePtr ()) TFastArrayTypeHelper::CGetFastArrayItemTypeFuncable::Requires(InFastArrayType * FastArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486638"></a>

## TFastArrayTypeHelper::__anonb885c1230102

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 242 · function

```
TFastArrayTypeHelper::__anonb885c1230102
```

Лямбда AST · строки 242–251

```
241 Захват лямбды — []
243 Если (TModels_V<CGetFastArrayItemTypeFuncable, FastArrayType>)
245   Возвращает FastArrayType::GetFastArrayItemTypePtr()
247 Иначе
249   Возвращает static_cast<int*>(nullptr)
```

<a id="sym-1486639"></a>

## TFastArrayTypeHelper::HasValidFastArrayItemType

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 259 · function

```
bool TFastArrayTypeHelper::HasValidFastArrayItemType()
```

AST · строки 259–259

```
259 Возвращает TIsDerivedFrom<FastArrayItemType, FFastArraySerializerItem>::IsDerived
```

<a id="sym-1486640"></a>

## FNetFastTArrayBaseState::FNetFastTArrayBaseState

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 267 · function

```
FNetFastTArrayBaseState::FNetFastTArrayBaseState()
```

AST · строки 267–269

```
268 Инициализирует — : ArrayReplicationKey(INDEX_NONE)
269 Пустое тело функции.
```

<a id="sym-1486641"></a>

## FNetFastTArrayBaseState::IsStateEqual

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 271 · function

```
bool FNetFastTArrayBaseState::IsStateEqual(INetDeltaBaseState * OtherState)
```

AST · строки 271–283

```
273 Объявляет — FNetFastTArrayBaseState * Other = static_cast<FNetFastTArrayBaseState*>(OtherState);
274 Цикл — for (auto It = IDToCLMap.CreateIterator(); It; ++It)
276   Объявляет — auto Ptr = Other->IDToCLMap.Find(It.Key());
277   Если (!Ptr || *Ptr != It.Value())
279     Возвращает false
282 Возвращает true
```

<a id="sym-1486642"></a>

## FNetFastTArrayBaseState::CountBytes

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 285 · function

```
void FNetFastTArrayBaseState::CountBytes(FArchive & Ar) const
```

Передаёт управление IDToCLMap.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает IDToCLMap.CountBytes(Ar)
```

<a id="sym-1486643"></a>

## FFastArraySerializerItem::FFastArraySerializerItem

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 302 · function

```
GENERATED_USTRUCT_BODY () FFastArraySerializerItem::FFastArraySerializerItem()
```

AST · строки 302–306

```
303 Инициализирует — : ReplicationID(INDEX_NONE), ReplicationKey(INDEX_NONE), MostRecentArrayReplicationKey(INDEX_NONE)
304 Пустое тело функции.
```

<a id="sym-1486644"></a>

## FFastArraySerializerItem::FFastArraySerializerItem

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 308 · function

```
FFastArraySerializerItem::FFastArraySerializerItem(const FFastArraySerializerItem & InItem)
```

AST · строки 308–312

```
309 Инициализирует — : ReplicationID(INDEX_NONE), ReplicationKey(INDEX_NONE), MostRecentArrayReplicationKey(INDEX_NONE)
310 Пустое тело функции.
```

<a id="sym-1486645"></a>

## FFastArraySerializerItem::operator =

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 314 · function

```
FFastArraySerializerItem & FFastArraySerializerItem::operator =(const FFastArraySerializerItem & In)
```

Границы Ctags · строки 314–323

```
316 Если (&In != this)
318   Записывает в ReplicationID значение INDEX_NONE
319   Записывает в ReplicationKey значение INDEX_NONE
320   Записывает в MostRecentArrayReplicationKey значение INDEX_NONE
322 Возвращает *this
```

<a id="sym-1486646"></a>

## FFastArraySerializerItem::PreReplicatedRemove

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 341 · function

```
void FFastArraySerializerItem::PreReplicatedRemove(const struct FFastArraySerializer & InArraySerializer)
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-1486647"></a>

## FFastArraySerializerItem::PostReplicatedAdd

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 349 · function

```
void FFastArraySerializerItem::PostReplicatedAdd(const struct FFastArraySerializer & InArraySerializer)
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-1486648"></a>

## FFastArraySerializerItem::PostReplicatedChange

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 356 · function

```
void FFastArraySerializerItem::PostReplicatedChange(const struct FFastArraySerializer & InArraySerializer)
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-1486649"></a>

## FFastArraySerializerItem::GetDebugString

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 364 · function

```
FString FFastArraySerializerItem::GetDebugString()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–364

```
364 Возвращает FString()
```

<a id="sym-1486650"></a>

## FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair::FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 389 · function

```
FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair::FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair(int32 _idx,int32 _id)
```

AST · строки 389–389

```
389 Инициализирует — : Idx(_idx), ID(_id)
389 Пустое тело функции.
```

<a id="sym-1486651"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 404 · prototype

```
ENUM_CLASS_FLAGS(EFastArraySerializerDeltaFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1486652"></a>

## FFastArraySerializer::FFastArraySerializer

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 412 · prototype

```
GENERATED_USTRUCT_BODY () FFastArraySerializer::FFastArraySerializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1486653"></a>

## FFastArraySerializer::~FFastArraySerializer

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 413 · prototype

```
FFastArraySerializer::~FFastArraySerializer()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487134)

<a id="sym-1486654"></a>

## FFastArraySerializer::MarkItemDirty

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 441 · function

```
void FFastArraySerializer::MarkItemDirty(FFastArraySerializerItem & Item)
```

AST · строки 441–454

```
443 Если (Item.ReplicationID == INDEX_NONE)
445   Записывает в Item.ReplicationID значение ++IDCounter
446   Если (IDCounter == INDEX_NONE)
448     Операция — IDCounter++
452 Операция — Item.ReplicationKey++
453 Вызывает MarkArrayDirty()
```

<a id="sym-1486655"></a>

## FFastArraySerializer::MarkArrayDirty

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 457 · function

```
void FFastArraySerializer::MarkArrayDirty()
```

AST · строки 457–465

```
459 Вызывает ItemMap.Reset()
460 Вызывает IncrementArrayReplicationKey()
463 Записывает в CachedNumItems значение INDEX_NONE
464 Записывает в CachedNumItemsToConsiderForWriting значение INDEX_NONE
```

<a id="sym-1486656"></a>

## FFastArraySerializer::IncrementArrayReplicationKey

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 467 · function

```
void FFastArraySerializer::IncrementArrayReplicationKey()
```

AST · строки 467–481

```
469 Операция — ArrayReplicationKey++
470 Если (ArrayReplicationKey == INDEX_NONE)
472   Операция — ArrayReplicationKey++
475 Ветка препроцессора — #if WITH_PUSH_MODEL
476   Если (OwningObject != nullptr && RepIndex != INDEX_NONE)
478     Вызывает MARK_PROPERTY_DIRTY_UNSAFE(OwningObject, RepIndex)
```

<a id="sym-1486657"></a>

## FFastArraySerializer::FastArrayDeltaSerialize

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 494 · prototype

```
bool FFastArraySerializer::FastArrayDeltaSerialize(TArray<Type> & Items,FNetDeltaSerializeInfo & Parms,SerializerType & ArraySerializer)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486689)

Комментарий исходника

```
Performs "standard" delta serialization on the items in the FastArraySerializer.
This method relies more on the INetSerializeCB interface and custom logic and sends all properties
that aren't marked as SkipRep, regardless of whether or not they've changed.
This will be less CPU intensive, but require more bandwidth.

@param Items				Array of items owned by ArraySerializer.
@param Parms				Set of parms that dictate what serialization will do / return.
@param ArraySerializer	The typed subclass of FFastArraySerializer that we're serializing.
```

<a id="sym-1486658"></a>

## FFastArraySerializer::PreReplicatedRemove

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 501 · function

```
void FFastArraySerializer::PreReplicatedRemove(const TArrayView<int32> & RemovedIndices,int32 FinalSize)
```

AST · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-1486659"></a>

## FFastArraySerializer::PostReplicatedAdd

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 508 · function

```
void FFastArraySerializer::PostReplicatedAdd(const TArrayView<int32> & AddedIndices,int32 FinalSize)
```

AST · строки 508–508

```
508 Пустое тело функции.
```

<a id="sym-1486660"></a>

## FFastArraySerializer::PostReplicatedChange

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 515 · function

```
void FFastArraySerializer::PostReplicatedChange(const TArrayView<int32> & ChangedIndices,int32 FinalSize)
```

AST · строки 515–515

```
515 Пустое тело функции.
```

<a id="sym-1486661"></a>

## FFastArraySerializer::CPostReplicatedReceiveFuncable::Requires

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 536 · prototype

```
decltype(FastArray->PostReplicatedReceive (Parameters)) FFastArraySerializer::CPostReplicatedReceiveFuncable::Requires(InFastArrayType * FastArray,const FFastArraySerializer::FPostReplicatedReceiveParameters & Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1486662"></a>

## FFastArraySerializer::ShouldWriteFastArrayItem

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 544 · function

```
bool FFastArraySerializer::ShouldWriteFastArrayItem(const Type & Item,const bool bIsWritingOnClient) const
```

AST · строки 544–547

```
546 Возвращает !bIsWritingOnClient || Item.ReplicationID != INDEX_NONE
```

<a id="sym-1486663"></a>

## FFastArraySerializer::SetDeltaSerializationEnabled

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 549 · function

```
void FFastArraySerializer::SetDeltaSerializationEnabled(const bool bEnabled)
```

AST · строки 549–566

```
551 Если (!EnumHasAnyFlags(DeltaFlags, EFastArraySerializerDeltaFlags::HasBeenSerialized))
553   Если (bEnabled)
555     Обновляет DeltaFlags операцией |= с EFastArraySerializerDeltaFlags::HasDeltaBeenRequested
557   Иначе
559     Обновляет DeltaFlags операцией &= с ~EFastArraySerializerDeltaFlags::HasDeltaBeenRequested
562 Иначе
564   Вызывает UE_LOGF(LogNetFastTArray, Log, "FFastArraySerializer::SetDeltaSerializationEnabled - Called after array has been serialized. Ignoring")
```

<a id="sym-1486664"></a>

## FFastArraySerializer::GetDeltaSerializationFlags

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 568 · function

```
const EFastArraySerializerDeltaFlags FFastArraySerializer::GetDeltaSerializationFlags() const
```

AST · строки 568–571

```
570 Возвращает DeltaFlags
```

<a id="sym-1486665"></a>

## FFastArraySerializer::GetMaxNumberOfAllowedChangesPerUpdate

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 573 · function

```
const int32 FFastArraySerializer::GetMaxNumberOfAllowedChangesPerUpdate()
```

AST · строки 573–576

```
575 Возвращает MaxNumberOfAllowedChangesPerUpdate
```

<a id="sym-1486666"></a>

## FFastArraySerializer::GetMaxNumberOfAllowedDeletionsPerUpdate

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 578 · function

```
const int32 FFastArraySerializer::GetMaxNumberOfAllowedDeletionsPerUpdate()
```

AST · строки 578–581

```
580 Возвращает MaxNumberOfAllowedDeletionsPerUpdate
```

<a id="sym-1486667"></a>

## FFastArraySerializer::CachePushModelState

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 584 · function

```
void FFastArraySerializer::CachePushModelState(UObject * Object,const uint16 PropertyRepIndex)
```

AST · строки 584–591

```
586 Если (OwningObject == nullptr && RepIndex == INDEX_NONE)
588   Записывает в OwningObject значение Object
589   Записывает в RepIndex значение PropertyRepIndex
```

<a id="sym-1486668"></a>

## FFastArraySerializer::TFastArraySerializeHelper::ConditionalRebuildItemMap

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 645 · prototype

```
void FFastArraySerializer::TFastArraySerializeHelper::ConditionalRebuildItemMap()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486680)

Комментарий исходника

```
Conditionally rebuilds the ID to Index map for items.
This is generally only necessary on first serialization, or if we receive deletes and
can no longer trust our ordering is correct.
```

<a id="sym-1486669"></a>

## FFastArraySerializer::TFastArraySerializeHelper::CalcNumItemsForConsideration

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 648 · prototype

```
int32 FFastArraySerializer::TFastArraySerializeHelper::CalcNumItemsForConsideration() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486681)

Комментарий исходника

```
Calculates the number of Items that actually need to be written.
```

<a id="sym-1486670"></a>

## FFastArraySerializer::TFastArraySerializeHelper::ConditionalLogSerializerState

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 651 · prototype

```
void FFastArraySerializer::TFastArraySerializeHelper::ConditionalLogSerializerState(const TMap<int32,int32> * OldIDToKeyMap) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486682)

Комментарий исходника

```
Conditionally logs the important state of the serializer. For debug purposes only.
```

<a id="sym-1486671"></a>

## FFastArraySerializer::TFastArraySerializeHelper::ConditionalCreateNewDeltaState

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 661 · prototype

```
bool FFastArraySerializer::TFastArraySerializeHelper::ConditionalCreateNewDeltaState(const TMap<int32,int32> & OldIDToKeyMap,const int32 BaseReplicationKey)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486683)

Комментарий исходника

```
Checks to see if the ArrayReplicationKey has changed, and if so creates a new DeltaState that
is passed out to the caller.
Note, this state may just be a copy of a previous state, or a brand new state.

@return	True if the keys were different and a state was created.
		False if the keys were the same, and we can skip serialization.
```

<a id="sym-1486672"></a>

## FFastArraySerializer::TFastArraySerializeHelper::BuildChangedAndDeletedBuffers

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 668 · prototype

```
void FFastArraySerializer::TFastArraySerializeHelper::BuildChangedAndDeletedBuffers(TMap<int32,int32> & NewIDToKeyMap,const TMap<int32,int32> * OldIDToKeyMap,TArray<FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair,TInlineAllocator<8>> & ChangedElements,TArray<int32,TInlineAllocator<8>> & DeletedElements)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486685)

Комментарий исходника

```
Iterates over the current set of properties, comparing their keys with our old state, to figure
out which have changed and need to be serialized. Also populates a list of elements that are
no longer in our list (by ID).
```

<a id="sym-1486673"></a>

## FFastArraySerializer::TFastArraySerializeHelper::BuildChangedAndDeletedBuffersFromDefault

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 677 · prototype

```
void FFastArraySerializer::TFastArraySerializeHelper::BuildChangedAndDeletedBuffersFromDefault(TMap<int32,int32> & NewIDToKeyMap,TArray<FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair,TInlineAllocator<8>> & ChangedElements) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486684)

Комментарий исходника

```
Variant of BuildChangedAndDeletedBuffersFromDefault used when we initialize from the default state which we are not suppose to modify
```

<a id="sym-1486674"></a>

## FFastArraySerializer::TFastArraySerializeHelper::WriteDeltaHeader

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 682 · prototype

```
void FFastArraySerializer::TFastArraySerializeHelper::WriteDeltaHeader(FFastArraySerializerHeader & Header) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486686)

Комментарий исходника

```
Writes out a FFastArraySerializerHeader
```

<a id="sym-1486675"></a>

## FFastArraySerializer::TFastArraySerializeHelper::ReadDeltaHeader

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 685 · prototype

```
bool FFastArraySerializer::TFastArraySerializeHelper::ReadDeltaHeader(FFastArraySerializerHeader & Header) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486687)

Комментарий исходника

```
Reads in a FFastArraySerializerHeader
```

<a id="sym-1486676"></a>

## FFastArraySerializer::TFastArraySerializeHelper::PostReceiveCleanup

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 693 · prototype

```
void FFastArraySerializer::TFastArraySerializeHelper::PostReceiveCleanup(FFastArraySerializerHeader & Header,TArray<int32,TInlineAllocator<8>> & ChangedIndices,TArray<int32,TInlineAllocator<8>> & AddedIndices,GuidMapType & GuidMap)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486688)

Комментарий исходника

```
Manages any cleanup work that needs to be done after receiving elements,
such as looking for items that were implicitly deleted, removing all deleted items,
firing off any PostReceive / PostDeleted events, etc.
```

<a id="sym-1486677"></a>

## FFastArraySerializer::TFastArraySerializeHelper::CallPostReplicatedReceiveOrNot

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 701 · function

```
TEnableIf<TModels_V<CPostReplicatedReceiveFuncable,FastArrayType,const FFastArraySerializer::FPostReplicatedReceiveParameters>,void>::Type FFastArraySerializer::TFastArraySerializeHelper::CallPostReplicatedReceiveOrNot(int32 OldArraySize)
```

AST с фрагментами · строки 701–707

```
703 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FFastArraySerializer::FPostReplicatedReceiveParameters PostReceivedParameters = { OldArraySize, Parms.bOutHasMoreUnmapped };
705 Вызывает ArraySerializer.PostReplicatedReceive(PostReceivedParameters)
706 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1486678"></a>

## FFastArraySerializer::TFastArraySerializeHelper::CallPostReplicatedReceiveOrNot

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 710 · function

```
TEnableIf<!TModels_V<CPostReplicatedReceiveFuncable,FastArrayType,const FFastArraySerializer::FPostReplicatedReceiveParameters>,void>::Type FFastArraySerializer::TFastArraySerializeHelper::CallPostReplicatedReceiveOrNot(int32)
```

AST · строки 710–710

```
710 Пустое тело функции.
```

<a id="sym-1486679"></a>

## FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 735 · prototype

```
bool FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs(TArray<Type> & Items,FNetDeltaSerializeInfo & Parms,SerializerType & ArraySerializer)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486690)

Комментарий исходника

```
Performs "struct delta" serialization on the items in the FastArraySerializer.
This method relies more directly on FRepLayout for management, and will only send properties
that have changed since the last update.
This is potentially more CPU intensive since we'll be doing comparisons, but should require less bandwidth.

For this method to work, the following **must** be true:
- Your array of FFastArraySerializerItems must be a top level UPROPERTY within your FFastArraySerializer.
- Your array of FFastArraySerializerItems must **not** be marked RepSkip.
- Your array of FFastArraySerializerItems must be the **only** replicated array of FFastArraySerializerItems within the FastArraySerializer.
	Note, it's OK to have multiple arrays of items, as long as only one is replicated (all others **must** be marked RepSkip).
- Your FFastArraySerializer must not be nested in a static array.
- Your array of FFastArraySerializerItem must not be nested in a static array.

@param Items				Array of items owned by ArraySerializer.
@param Parms				Set of parms that dictate what serialization will do / return.
@param ArraySerializer	The typed subclass of FFastArraySerializer that we're serializing.
```

<a id="sym-1486680"></a>

## FFastArraySerializer::TFastArraySerializeHelper::ConditionalRebuildItemMap

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 748 · function

```
void FFastArraySerializer::TFastArraySerializeHelper::ConditionalRebuildItemMap()
```

Границы Ctags · строки 748–773

```
750 Если ((Parms.bUpdateUnmappedObjects || Parms.Writer == NULL) && ArraySerializer.ItemMap.Num() != Items.Num())
752   Вызывает SCOPE_CYCLE_COUNTER(STAT_NetSerializeFastArray_BuildMap)
753   Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize: Recreating Items map. Struct: %ls, Items.Num: %d Map.Num: %d", *Struct->GetOwnerStruct()->GetName(), Items.Num(), ArraySerializer.ItemMap.Num())
754   Вызывает ArraySerializer.ItemMap.Empty()
755   Цикл — for (int32 i = 0; i < Items.Num(); ++i)
757     Если (Items[i].ReplicationID == INDEX_NONE)
759       Если (Parms.Writer)
761         Вызывает UE_LOGF(LogNetFastTArray, Warning, "FastArrayDeltaSerialize: Item with uninitialized ReplicationID. Struct: %ls, ItemIndex: %i", *Struct->GetOwnerStruct()->GetName(), i)
763       Иначе
766         Переходит к следующей итерации — continue;
770     Вызывает ArraySerializer.ItemMap.Add(Items[i].ReplicationID, i)
```

<a id="sym-1486681"></a>

## FFastArraySerializer::TFastArraySerializeHelper::CalcNumItemsForConsideration

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 776 · function

```
int32 FFastArraySerializer::TFastArraySerializeHelper::CalcNumItemsForConsideration() const
```

Границы Ctags · строки 776–790

```
778 Объявляет — int32 Count = 0;
781 Перебор — for (const Type& Item : Items)
783   Если (ArraySerializer.template ShouldWriteFastArrayItem<Type, SerializerType>(Item, Parms.bIsWritingOnClient))
785     Операция — Count++
789 Возвращает Count
```

<a id="sym-1486682"></a>

## FFastArraySerializer::TFastArraySerializeHelper::ConditionalLogSerializerState

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 793 · function

```
void FFastArraySerializer::TFastArraySerializeHelper::ConditionalLogSerializerState(const TMap<int32,int32> * OldIDToKeyMap) const
```

Границы Ctags · строки 793–816

```
796 Если (UE_LOG_ACTIVE(LogNetFastTArray, Log))
798   Объявляет — FString CurrentState = FString::Printf(TEXT("Current: %d "), ArraySerializer.ArrayReplicationKey);
799   Перебор — for (const Type& Item : Items)
801     Обновляет CurrentState операцией += с FString::Printf(TEXT("[%d/%d], "), Item.ReplicationID, Item.ReplicationKey)
803   Вызывает UE_LOGF(LogNetFastTArray, Log, "%ls", *CurrentState)
806   Объявляет — FString ClientStateStr = FString::Printf(TEXT("Client: %d "), Parms.OldState ? ((FNetFastTArrayBaseState*)Parms.OldState)->ArrayReplicationKey : 0);
807   Если (OldIDToKeyMap)
809     Перебор — for (const TPair<int32, int32>& KeyValuePair : *OldIDToKeyMap)
811       Обновляет ClientStateStr операцией += с FString::Printf(TEXT("[%d/%d], "), KeyValuePair.Key, KeyValuePair.Value)
814   Вызывает UE_LOGF(LogNetFastTArray, Log, "%ls", *ClientStateStr)
```

<a id="sym-1486683"></a>

## FFastArraySerializer::TFastArraySerializeHelper::ConditionalCreateNewDeltaState

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 819 · function

```
bool FFastArraySerializer::TFastArraySerializeHelper::ConditionalCreateNewDeltaState(const TMap<int32,int32> & OldIDToKeyMap,const int32 BaseReplicationKey)
```

Границы Ctags · строки 819–854

```
821 Если (ArraySerializer.ArrayReplicationKey == BaseReplicationKey)
824   Если (ArraySerializer.CachedNumItems == INDEX_NONE || ArraySerializer.CachedNumItems != Items.Num() || ArraySerializer.CachedNumItemsToConsiderForWriting == INDEX_NONE)
828     Записывает в ArraySerializer.CachedNumItems значение Items.Num()
829     Записывает в ArraySerializer.CachedNumItemsToConsiderForWriting значение CalcNumItemsForConsideration()
832   Если (UNLIKELY(OldIDToKeyMap.Num() != ArraySerializer.CachedNumItemsToConsiderForWriting))
834     Вызывает UE_LOGF(LogNetFastTArray, Warning, "OldMap size (%d) does not match item count (%d) for struct (%ls), missing a MarkArrayDirty on element add/remove?", OldIDToKeyMap.Num(), ArraySerializer.CachedNumItemsToConsiderForWriting, *Struct->GetOwnerStruct()->GetName())
837   Если (Parms.OldState)
840     Записывает в *Parms.NewState значение Parms.OldState->AsShared()
842   Иначе
845     Объявляет — FNetFastTArrayBaseState* NewState = new FNetFastTArrayBaseState();
846     Записывает в *Parms.NewState значение MakeShareable(NewState)
847     Записывает в NewState->ArrayReplicationKey значение ArraySerializer.ArrayReplicationKey
850   Возвращает false
853 Возвращает true
```

<a id="sym-1486684"></a>

## FFastArraySerializer::TFastArraySerializeHelper::BuildChangedAndDeletedBuffersFromDefault

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 857 · function

```
void FFastArraySerializer::TFastArraySerializeHelper::BuildChangedAndDeletedBuffersFromDefault(TMap<int32,int32> & NewIDToKeyMap,TArray<FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair,TInlineAllocator<8>> & ChangedElements) const
```

Границы Ctags · строки 857–893

```
861 Объявляет — const int32 NumConsideredItems = CalcNumItemsForConsideration();
864 Вызывает check(Parms.bIsInitializingBaseFromDefault)
869 Цикл — for (int32 i = 0; i < Items.Num(); ++i)
871   Объявляет — Type& Item = Items[i];
873   Вызывает UE_LOGF(LogNetFastTArray, Log, "    Array[%d] - ID %d. CL %d.", i, Item.ReplicationID, Item.ReplicationKey)
874   Если (!ArraySerializer.template ShouldWriteFastArrayItem<Type, SerializerType>(Item, Parms.bIsWritingOnClient))
877     Переходит к следующей итерации — continue;
881   Если (Item.ReplicationID == INDEX_NONE)
883     Вызывает UE_LOGF(LogNetFastTArray, Log, "    FastArraySerializer::BuildChangedAndDeletedBuffersFromDefault Item with uninitialized ReplicationID detected in. Struct: %ls, ItemIndex: %i", *Parms.DebugName, i)
884     Переходит к следующей итерации — continue;
887   Вызывает NewIDToKeyMap.Add(Item.ReplicationID, Item.ReplicationKey)
889   Вызывает UE_LOGF(LogNetFastTArray, Log, "       New! Element ID: %d. %ls", Item.ReplicationID, *Item.GetDebugString())
891   Вызывает ChangedElements.Add(FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair(i, Item.ReplicationID))
```

<a id="sym-1486685"></a>

## FFastArraySerializer::TFastArraySerializeHelper::BuildChangedAndDeletedBuffers

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 896 · function

```
void FFastArraySerializer::TFastArraySerializeHelper::BuildChangedAndDeletedBuffers(TMap<int32,int32> & NewIDToKeyMap,const TMap<int32,int32> * OldIDToKeyMap,TArray<FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair,TInlineAllocator<8>> & ChangedElements,TArray<int32,TInlineAllocator<8>> & DeletedElements)
```

Границы Ctags · строки 896–977

```
902 Вызывает ConditionalLogSerializerState(OldIDToKeyMap)
904 Объявляет — const int32 NumConsideredItems = CalcNumItemsForConsideration();
906 Объявляет — int32 DeleteCount = (OldIDToKeyMap ? OldIDToKeyMap->Num() : 0) - NumConsideredItems;
907 Вызывает UE_LOGF(LogNetFastTArray, Log, "NetSerializeItemDeltaFast: %ls. DeleteCount: %d", *Parms.DebugName, DeleteCount)
912 Цикл — for (int32 i = 0; i < Items.Num(); ++i)
914   Объявляет — Type& Item = Items[i];
916   Вызывает UE_LOGF(LogNetFastTArray, Log, "    Array[%d] - ID %d. CL %d.", i, Item.ReplicationID, Item.ReplicationKey)
917   Если (!ArraySerializer.template ShouldWriteFastArrayItem<Type, SerializerType>(Item, Parms.bIsWritingOnClient))
920     Переходит к следующей итерации — continue;
925   Если (Item.ReplicationID == INDEX_NONE)
927     Вызывает ArraySerializer.MarkItemDirty(Item)
930   Вызывает NewIDToKeyMap.Add(Item.ReplicationID, Item.ReplicationKey)
932   Объявляет — const int32* OldValuePtr = OldIDToKeyMap ? OldIDToKeyMap->Find(Item.ReplicationID) : NULL;
933   Если (OldValuePtr)
935     Если (*OldValuePtr == Item.ReplicationKey)
937       Вызывает UE_LOGF(LogNetFastTArray, Log, "       Stayed The Same - Skipping")
940       Переходит к следующей итерации — continue;
942     Иначе
944       Вызывает UE_LOGF(LogNetFastTArray, Log, "       Changed! Was: %d. Element ID: %d. %ls", *OldValuePtr, Item.ReplicationID, *Item.GetDebugString())
947       Вызывает ChangedElements.Add(FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair(i, Item.ReplicationID))
950   Иначе
952     Вызывает UE_LOGF(LogNetFastTArray, Log, "       New! Element ID: %d. %ls", Item.ReplicationID, *Item.GetDebugString())
955     Вызывает ChangedElements.Add(FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair(i, Item.ReplicationID))
956     Операция — ++DeleteCount
961 Если (DeleteCount > 0 && OldIDToKeyMap)
963   Цикл — for (auto It = OldIDToKeyMap->CreateConstIterator(); It; ++It)
965     Если (!NewIDToKeyMap.Contains(It.Key()))
967       Вызывает UE_LOGF(LogNetFastTArray, Log, "   Deleting ID: %d", It.Key())
969       Вызывает DeletedElements.Add(It.Key())
970       Если (--DeleteCount <= 0)
972         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1486686"></a>

## FFastArraySerializer::TFastArraySerializeHelper::WriteDeltaHeader

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 980 · function

```
void FFastArraySerializer::TFastArraySerializeHelper::WriteDeltaHeader(FFastArraySerializerHeader & Header) const
```

Границы Ctags · строки 980–1010

```
982 Объявляет — FBitWriter& Writer = *Parms.Writer;
984 Операция — Writer << Header.ArrayReplicationKey
985 Операция — Writer << Header.BaseReplicationKey
987 Объявляет — int32 NumDeletes = Header.DeletedIndices.Num();
988 Операция — Writer << NumDeletes
990 Операция — Writer << Header.NumChanged
992 Вызывает UE_LOGF(LogNetFastTArray, Log, "   Writing Bunch. NumChange: %d. NumDel: %d [%d/%d]", Header.NumChanged, Header.DeletedIndices.Num(), Header.ArrayReplicationKey, Header.BaseReplicationKey)
995 Объявляет — const int32 MaxNumDeleted = FFastArraySerializer::GetMaxNumberOfAllowedDeletionsPerUpdate();
996 Объявляет — const int32 MaxNumChanged = FFastArraySerializer::GetMaxNumberOfAllowedChangesPerUpdate();
1000 Вызывает UE_CLOGF(NumDeletes > MaxNumDeleted, LogNetFastTArray, Warning, "NumDeletes > GetMaxNumberOfAllowedDeletionsPerUpdate: %d > %d. (Write)", NumDeletes, MaxNumDeleted)
1001 Вызывает UE_CLOGF(Header.NumChanged > MaxNumChanged, LogNetFastTArray, Warning, "NumChanged > GetMaxNumberOfAllowedChangesPerUpdate: %d > %d. (Write)", Header.NumChanged, MaxNumChanged)
1004 Цикл — for (auto It = Header.DeletedIndices.CreateIterator(); It; ++It)
1006   Объявляет — int32 ID = *It;
1007   Операция — Writer << ID
1008   Вызывает UE_LOGF(LogNetFastTArray, Log, "   Deleted ElementID: %d", ID)
```

<a id="sym-1486687"></a>

## FFastArraySerializer::TFastArraySerializeHelper::ReadDeltaHeader

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 1013 · function

```
bool FFastArraySerializer::TFastArraySerializeHelper::ReadDeltaHeader(FFastArraySerializerHeader & Header) const
```

Границы Ctags · строки 1013–1074

```
1015 Объявляет — FBitReader& Reader = *Parms.Reader;
1021 Операция — Reader << Header.ArrayReplicationKey
1022 Операция — Reader << Header.BaseReplicationKey
1024 Объявляет — int32 NumDeletes = 0;
1025 Операция — Reader << NumDeletes
1027 Вызывает UE_LOGF(LogNetFastTArray, Log, "Received [%d/%d].", Header.ArrayReplicationKey, Header.BaseReplicationKey)
1029 Объявляет — const int32 MaxNumDeleted = FFastArraySerializer::GetMaxNumberOfAllowedDeletionsPerUpdate();
1030 Если (NumDeletes > MaxNumDeleted)
1032   Вызывает UE_LOGF(LogNetFastTArray, Warning, "NumDeletes > GetMaxNumberOfAllowedDeletionsPerUpdate: %d > %d. (Read)", NumDeletes, MaxNumDeleted)
1033   Вызывает Reader.SetError()
1034   Возвращает false
1037 Операция — Reader << Header.NumChanged
1039 Объявляет — const int32 MaxNumChanged = FFastArraySerializer::GetMaxNumberOfAllowedChangesPerUpdate();
1040 Если (Header.NumChanged > MaxNumChanged)
1042   Вызывает UE_LOGF(LogNetFastTArray, Warning, "NumChanged > GetMaxNumberOfAllowedChangesPerUpdate: %d > %d. (Read)", Header.NumChanged, MaxNumChanged)
1043   Вызывает Reader.SetError()
1044   Возвращает false
1047 Вызывает UE_LOGF(LogNetFastTArray, Log, "Read NumChanged: %d NumDeletes: %d.", Header.NumChanged, NumDeletes)
1052 Если (NumDeletes > 0)
1054   Цикл — for (int32 i = 0; i < NumDeletes; ++i)
1056     Объявляет — int32 ElementID = 0;
1057     Операция — Reader << ElementID
1059     Объявляет — int32* ElementIndexPtr = ArraySerializer.ItemMap.Find(ElementID);
1060     Если (ElementIndexPtr)
1062       Объявляет — int32 DeleteIndex = *ElementIndexPtr;
1063       Вызывает Header.DeletedIndices.Add(DeleteIndex)
1064       Вызывает UE_LOGF(LogNetFastTArray, Log, "   Adding ElementID: %d for deletion", ElementID)
1066     Иначе
1068       Вызывает UE_LOGF(LogNetFastTArray, Log, "   Couldn't find ElementID: %d for deletion!", ElementID)
1073 Возвращает true
```

<a id="sym-1486688"></a>

## FFastArraySerializer::TFastArraySerializeHelper::PostReceiveCleanup

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 1078 · function

```
void FFastArraySerializer::TFastArraySerializeHelper::PostReceiveCleanup(FFastArraySerializerHeader & Header,TArray<int32,TInlineAllocator<8>> & ChangedIndices,TArray<int32,TInlineAllocator<8>> & AddedIndices,GuidMapType & GuidMap)
```

Границы Ctags с фрагментами · строки 1078–1203

```
1084 Вызывает CSV_SCOPED_TIMING_STAT(Networking, FastArray_Apply)
1091 Если (!Parms.bInternalAck)
1093   Цикл — for (int32 idx = 0; idx < Items.Num(); ++idx)
1095     Объявляет — Type& Item = Items[idx];
1096     Если (Item.MostRecentArrayReplicationKey < Header.ArrayReplicationKey && Item.MostRecentArrayReplicationKey > Header.BaseReplicationKey)
1099       Если (!Header.DeletedIndices.Contains(idx))
1102         Вызывает UE_LOGF(LogNetFastTArray, Log, "Adding implicit delete for ElementID: %d. MostRecentArrayReplicationKey: %d. Current Payload: [%d/%d]", Item.ReplicationID, Item.MostRecentArrayReplicationKey, Header.ArrayReplicationKey, Header.BaseReplicationKey)
1105         Вызывает Header.DeletedIndices.Add(idx)
1113 Если (Header.DeletedIndices.Num() > 0 || Header.NumChanged > 0)
1115   Вызывает ArraySerializer.IncrementArrayReplicationKey()
1122 Объявляет — int32 PreRemoveSize = Items.Num();
1123 Объявляет — int32 FinalSize = PreRemoveSize - Header.DeletedIndices.Num();
1124 Перебор — for (int32 idx : Header.DeletedIndices)
1126   Если (Items.IsValidIndex(idx))
1129     Если (GuidMap.Remove(Items[idx].ReplicationID) > 0)
1131       Записывает в Parms.bGuidListsChanged значение true
1135     Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1136       Если (Parms.bCallFastArrayClientCallbacks)
1136         Операция — 
1139     Вызывает Items[idx].PreReplicatedRemove(ArraySerializer)
1144 Фрагмент с неоднозначным синтаксисом — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE if (Parms.bCallFastArrayClientCallbacks) #endif { ArraySerializer.PreReplicatedRemove(Header.DeletedIndices, FinalSize); } if (PreRemoveSize != Items.Num()) { UE_LOGF(LogNetFastTArray, Error, "Item size changed after PreReplicatedRemove! PremoveSize: %d  Item.Num: %d", PreRemoveSize, Items.Num()); } #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE if (Parms.bCallFastArrayClientCallbacks) #endif { for (int32 idx : AddedIndices) { Items[idx].PostReplicatedAdd(ArraySerializer); } ArraySerializer.PostReplicatedAdd(AddedIndices, FinalSize); } #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE if (Parms.bCallFastArrayClientCallbacks) #endif { for (int32 idx : ChangedIndices) { Items[idx].PostReplicatedChange(ArraySerializer); } ArraySerializer.PostReplicatedChange(ChangedIndices, FinalSize); } if (PreRemoveSize != Items.Num()) { UE_LOGF(LogNetFastTArray, Error, "Item size changed after PostReplicatedAdd/PostReplicatedChange! PremoveSize: %d  Item.Num: %d", PreRemoveSize, Items.Num()); } if (Header.DeletedIndices.Num() > 0) { Header.DeletedIndices.Sort(); for (int32 i = Header.DeletedIndices.Num() - 1; i >= 0; --i) { int32 DeleteIndex = Header.DeletedIndices[i]; if (Items.IsValidIndex(DeleteIndex)) { Items.RemoveAtSwap(DeleteIndex, EAllowShrinking::No); UE_LOGF(LogNetFastTArray, Log, "   Deleting: %d", DeleteIndex); } } // Clear the map now that the indices are all shifted around. This kind of sucks, we could use slightly better data structures here I think. // This will force the ItemMap to be rebuilt for the current Items array ArraySerializer.ItemMap.Empty(); }
```

<a id="sym-1486689"></a>

## FFastArraySerializer::FastArrayDeltaSerialize

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 1207 · function

```
bool FFastArraySerializer::FastArrayDeltaSerialize(TArray<Type> & Items,FNetDeltaSerializeInfo & Parms,SerializerType & ArraySerializer)
```

AST с фрагментами · строки 1207–1624

```
1213 Если (EnumHasAllFlags(ArraySerializer.DeltaFlags, EFastArraySerializerDeltaFlags::IsUsingDeltaSerialization))
1215   Возвращает FastArrayDeltaSerialize_DeltaSerializeStructs(Items, Parms, ArraySerializer)
1218 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_NetSerializeFastArray, GUseDetailedScopeCounters)
1219 Объявляет — class UScriptStruct* InnerStruct = Type::StaticStruct();
1221 Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize for %ls. %ls. %ls", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName(), Parms.Reader ? TEXT("Reading") : TEXT("Writing"))
1223 Объявляет — TFastArraySerializeHelper<Type, SerializerType> Helper{ InnerStruct, Items, ArraySerializer, Parms };
1233 Вызывает Helper.ConditionalRebuildItemMap()
1235 Если ( Parms.GatherGuidReferences )
1237   Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize for %ls. %ls. GatherGuidReferences", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1240   Перебор — for ( const auto& GuidReferencesPair : ArraySerializer.GuidReferencesMap )
1242     Объявляет — const FFastArraySerializerGuidReferences& GuidReferences = GuidReferencesPair.Value;
1244     Вызывает Parms.GatherGuidReferences->Append( GuidReferences.UnmappedGUIDs )
1245     Вызывает Parms.GatherGuidReferences->Append( GuidReferences.MappedDynamicGUIDs )
1247     Если ( Parms.TrackedGuidMemoryBytes )
1249       Обновляет *Parms.TrackedGuidMemoryBytes операцией += с GuidReferences.Buffer.Num()
1253   Возвращает true
1256 Если ( Parms.MoveGuidToUnmapped )
1258   Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize for %ls. %ls. MovedGuidToUnmapped", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1260   Объявляет — bool bFound = false;
1262   Объявляет — const FNetworkGUID GUID = *Parms.MoveGuidToUnmapped;
1265   Перебор — for ( auto& GuidReferencesPair : ArraySerializer.GuidReferencesMap )
1267     Объявляет — FFastArraySerializerGuidReferences& GuidReferences = GuidReferencesPair.Value;
1269     Если ( GuidReferences.MappedDynamicGUIDs.Contains( GUID ) )
1271       Вызывает GuidReferences.MappedDynamicGUIDs.Remove( GUID )
1272       Вызывает GuidReferences.UnmappedGUIDs.Add( GUID )
1273       Записывает в bFound значение true
1277   Возвращает bFound
1280 Если ( Parms.bUpdateUnmappedObjects )
1282   Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize for %ls. %ls. UpdateUnmappedObjects", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1284   Объявляет — TArray<int32, TInlineAllocator<8>> ChangedIndices;
1287   Цикл — for ( auto It = ArraySerializer.GuidReferencesMap.CreateIterator(); It; ++It )
1290     Объявляет — const int32 ElementID = It.Key();
1293     Объявляет — FFastArraySerializerGuidReferences& GuidReferences = It.Value();
1295     Если ( ( GuidReferences.UnmappedGUIDs.Num() == 0 && GuidReferences.MappedDynamicGUIDs.Num() == 0 ) || ArraySerializer.ItemMap.Find( ElementID ) == NULL )
1298       Вызывает It.RemoveCurrent()
1299       Переходит к следующей итерации — continue;
1303     Объявляет — bool bMappedSomeGUIDs = false;
1305     Цикл — for ( auto UnmappedIt = GuidReferences.UnmappedGUIDs.CreateIterator(); UnmappedIt; ++UnmappedIt )
1307       Объявляет — const FNetworkGUID& GUID = *UnmappedIt;
1309       Если ( Parms.Map->IsGUIDBroken( GUID, false ) )
1312         Вызывает UE_LOGF( LogNetFastTArray, Warning, "FastArrayDeltaSerialize: Broken GUID. NetGuid: %ls", *GUID.ToString() )
1313         Вызывает UnmappedIt.RemoveCurrent()
1314         Переходит к следующей итерации — continue;
1317       Объявляет — UObject* Object = Parms.Map->GetObjectFromNetGUID( GUID, false );
1319       Если ( Object != NULL )
1322         Если ( GUID.IsDynamic() )
1324           Вызывает GuidReferences.MappedDynamicGUIDs.Add( GUID )
1326         Вызывает UnmappedIt.RemoveCurrent()
1327         Записывает в bMappedSomeGUIDs значение true
1332     Если ( bMappedSomeGUIDs )
1334       Записывает в Parms.bOutSomeObjectsWereMapped значение true
1336       Если ( !Parms.bCalledPreNetReceive )
1339         Вызывает Parms.Object->PreNetReceive()
1340         Записывает в Parms.bCalledPreNetReceive значение true
1343       Объявляет — const int32 ElementIndex = ArraySerializer.ItemMap.FindChecked(ElementID);
1344       Объявляет — Type* ThisElement = &Items[ElementIndex];
1346       Вызывает ChangedIndices.Add(ElementIndex)
1349       Объявляет — FNetBitReader Reader( Parms.Map, GuidReferences.Buffer.GetData(), GuidReferences.NumBufferBits );
1352       Записывает в Parms.Struct значение InnerStruct
1353       Записывает в Parms.Data значение ThisElement
1354       Записывает в Parms.Reader значение &Reader
1355       Вызывает Parms.NetSerializeCB->NetSerializeStruct(Parms)
1357       Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1358         Если (Parms.bCallFastArrayClientCallbacks)
1358           Операция — 
1362       Вызывает ThisElement->PostReplicatedChange(ArraySerializer)
1367     Если ( GuidReferences.UnmappedGUIDs.Num() == 0 && GuidReferences.MappedDynamicGUIDs.Num() == 0 )
1369       Вызывает It.RemoveCurrent()
1374   Если ( ArraySerializer.GuidReferencesMap.Num() > 0 )
1376     Записывает в Parms.bOutHasMoreUnmapped значение true
1379   Если (Parms.bOutSomeObjectsWereMapped)
1381     Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1382       Если (Parms.bCallFastArrayClientCallbacks)
1382         Операция — 
1385     Вызывает ArraySerializer.PostReplicatedChange(ChangedIndices, Items.Num())
1386     Вызывает Helper.CallPostReplicatedReceiveOrNot(Items.Num())
1389   Возвращает true
1395 Если (!EnumHasAnyFlags(ArraySerializer.DeltaFlags, EFastArraySerializerDeltaFlags::HasBeenSerialized))
1397   Обновляет ArraySerializer.DeltaFlags операцией |= с EFastArraySerializerDeltaFlags::HasBeenSerialized
1398   Если (Parms.bSupportsFastArrayDeltaStructSerialization && EnumHasAnyFlags(ArraySerializer.DeltaFlags, EFastArraySerializerDeltaFlags::HasDeltaBeenRequested))
1400     Обновляет ArraySerializer.DeltaFlags операцией |= с EFastArraySerializerDeltaFlags::IsUsingDeltaSerialization
1401     Возвращает FastArrayDeltaSerialize_DeltaSerializeStructs(Items, Parms, ArraySerializer)
1405 Если (Parms.Writer)
1407   Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize for %ls. %ls. Writing", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1412   Вызывает check(Parms.Struct)
1413   Объявляет — FBitWriter& Writer = *Parms.Writer;
1416   Объявляет — TMap<int32, int32> * OldMap = nullptr;
1417   Объявляет — int32 BaseReplicationKey = INDEX_NONE;
1420   Если (Parms.OldState)
1422     Записывает в OldMap значение &((FNetFastTArrayBaseState*)Parms.OldState)->IDToCLMap
1423     Записывает в BaseReplicationKey значение ((FNetFastTArrayBaseState*)Parms.OldState)->ArrayReplicationKey
1427     Если (!Helper.ConditionalCreateNewDeltaState(*OldMap, BaseReplicationKey))
1429       Возвращает false
1434   Объявляет — FNetFastTArrayBaseState * NewState = new FNetFastTArrayBaseState();
1436   Вызывает check(Parms.NewState)
1437   Записывает в *Parms.NewState значение MakeShareable( NewState )
1438   Объявляет — TMap<int32, int32>& NewMap = NewState->IDToCLMap;
1439   Записывает в NewState->ArrayReplicationKey значение ArraySerializer.ArrayReplicationKey
1441   Объявляет — FFastArraySerializerHeader Header{ ArraySerializer.ArrayReplicationKey, BaseReplicationKey, 0 };
1447   Объявляет — TArray<FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair, TInlineAllocator<8>> ChangedElements;
1450   Если (Parms.bIsInitializingBaseFromDefault)
1452     Вызывает Helper.BuildChangedAndDeletedBuffersFromDefault(NewMap, ChangedElements)
1454   Иначе
1456     Вызывает Helper.BuildChangedAndDeletedBuffers(NewMap, OldMap, ChangedElements, Header.DeletedIndices)
1459     Записывает в NewState->ArrayReplicationKey значение ArraySerializer.ArrayReplicationKey
1469   Записывает в Header.NumChanged значение ChangedElements.Num()
1470   Вызывает Helper.WriteDeltaHeader(Header)
1473   Цикл — for (auto It = ChangedElements.CreateIterator(); It; ++It)
1475     Объявляет — void* ThisElement = &Items[It->Idx];
1478     Объявляет — uint32 ID = It->ID;
1479     Операция — Writer << ID
1481     Вызывает UE_LOGF(LogNetFastTArray, Log, "   Changed ElementID: %d", ID)
1483     Записывает в Parms.Struct значение InnerStruct
1484     Записывает в Parms.Data значение ThisElement
1485     Вызывает Parms.NetSerializeCB->NetSerializeStruct(Parms)
1488 Иначе
1490   Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize for %ls. %ls. Reading", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1495   Вызывает check(Parms.Reader)
1496   Объявляет — FBitReader& Reader = *Parms.Reader;
1498   Объявляет — FFastArraySerializerHeader Header;
1499   Если (!Helper.ReadDeltaHeader(Header))
1501     Возвращает false
1504   Объявляет — const int32 OldNumItems = Items.Num();
1505   Объявляет — TArray<int32, TInlineAllocator<8>> ChangedIndices;
1506   Объявляет — TArray<int32, TInlineAllocator<8>> AddedIndices;
1511   Цикл — for(int32 i = 0; i < Header.NumChanged; ++i)
1513     Объявляет — int32 ElementID = 0;
1514     Операция — Reader << ElementID
1516     Объявляет — int32* ElementIndexPtr = ArraySerializer.ItemMap.Find(ElementID);
1517     Объявляет — int32 ElementIndex = 0;
1518     Объявляет — Type* ThisElement = nullptr;
1520     Если (!ElementIndexPtr)
1522       Вызывает UE_LOGF(LogNetFastTArray, Log, "   New. ID: %d. New Element!", ElementID)
1524       Записывает в ThisElement значение &Items.AddDefaulted_GetRef()
1525       Записывает в ThisElement->ReplicationID значение ElementID
1527       Записывает в ElementIndex значение Items.Num()-1
1528       Вызывает ArraySerializer.ItemMap.Add(ElementID, ElementIndex)
1530       Вызывает AddedIndices.Add(ElementIndex)
1532     Иначе
1534       Вызывает UE_LOGF(LogNetFastTArray, Log, "   Changed. ID: %d -> Idx: %d", ElementID, *ElementIndexPtr)
1535       Записывает в ElementIndex значение *ElementIndexPtr
1536       Записывает в ThisElement значение &Items[ElementIndex]
1537       Вызывает ChangedIndices.Add(ElementIndex)
1541     Записывает в ThisElement->MostRecentArrayReplicationKey значение Header.ArrayReplicationKey
1544     Операция — ThisElement->ReplicationKey++
1547     Вызывает Parms.Map->ResetTrackedGuids( true )
1550     Объявляет — FBitReaderMark Mark( Reader );
1552     Записывает в Parms.Struct значение InnerStruct
1553     Записывает в Parms.Data значение ThisElement
1554     Вызывает Parms.NetSerializeCB->NetSerializeStruct(Parms)
1556     Если ( !Reader.IsError() )
1559       Объявляет — const TSet< FNetworkGUID >& TrackedUnmappedGuids = Parms.Map->GetTrackedUnmappedGuids();
1560       Объявляет — const TSet< FNetworkGUID >& TrackedMappedDynamicGuids = Parms.Map->GetTrackedDynamicMappedGuids();
1562       Если ( TrackedUnmappedGuids.Num() || TrackedMappedDynamicGuids.Num() )
1564         Объявляет — FFastArraySerializerGuidReferences& GuidReferences = ArraySerializer.GuidReferencesMap.FindOrAdd( ElementID );
1567         Если ( !NetworkGuidSetsAreSame( GuidReferences.UnmappedGUIDs, TrackedUnmappedGuids ) )
1570           Записывает в GuidReferences.UnmappedGUIDs значение TrackedUnmappedGuids
1571           Записывает в Parms.bGuidListsChanged значение true
1574         Если ( !NetworkGuidSetsAreSame( GuidReferences.MappedDynamicGUIDs, TrackedMappedDynamicGuids ) )
1577           Записывает в GuidReferences.MappedDynamicGUIDs значение TrackedMappedDynamicGuids
1578           Записывает в Parms.bGuidListsChanged значение true
1581         Вызывает GuidReferences.Buffer.Empty()
1584         Вызывает check(Reader.GetPosBits() - Mark.GetPos() <= TNumericLimits<int32>::Max())
1585         Записывает в GuidReferences.NumBufferBits значение int32(Reader.GetPosBits() - Mark.GetPos())
1588         Вызывает Mark.Copy( Reader, GuidReferences.Buffer )
1591         Если ( TrackedUnmappedGuids.Num() )
1593           Записывает в Parms.bOutHasMoreUnmapped значение true
1596       Иначе
1599         Вызывает ArraySerializer.GuidReferencesMap.Remove( ElementID )
1604     Вызывает Parms.Map->ResetTrackedGuids( false )
1606     Если ( Reader.IsError() )
1608       Вызывает UE_LOGF( LogNetFastTArray, Warning, "Parms.NetSerializeCB->NetSerializeStruct: Reader.IsError() == true" )
1609       Возвращает false
1613   Вызывает Helper.template PostReceiveCleanup<>(Header, ChangedIndices, AddedIndices, ArraySerializer.GuidReferencesMap)
1615   Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1616     Если (Parms.bCallFastArrayClientCallbacks)
1616       Операция — 
1619   Вызывает Helper.CallPostReplicatedReceiveOrNot(OldNumItems)
1623 Возвращает true
```

<a id="sym-1486690"></a>

## FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 1645 · function

```
bool FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs(TArray<Type> & Items,FNetDeltaSerializeInfo & Parms,SerializerType & ArraySerializer)
```

AST с фрагментами · строки 1645–1869

```
1657 Операция — struct FFastArrayItemCallbackHelper { static void PreReplicatedRemove(void* FastArrayItem, const struct FFastArrayDeltaSerializeParams& Params) { reinterpret_cast<Type*>(FastArrayItem)->PreReplicatedRemove(static_cast<SerializerType&>(Params.ArraySerializer)); } static void PostReplicatedAdd(void* FastArrayItem, const struct FFastArrayDeltaSerializeParams& Params) { reinterpret_cast<Type*>(FastArrayItem)->PostReplicatedAdd(static_cast<SerializerType&>(Params.ArraySerializer)); } static void PostReplicatedChange(void* FastArrayItem, const struct FFastArrayDeltaSerializeParams& Params) { reinterpret_cast<Type*>(FastArrayItem)->PostReplicatedChange(static_cast<SerializerType&>(Params.ArraySerializer)); } static void ReceivedItem(void* FastArrayItem, const FFastArrayDeltaSerializeParams& Params, const uint32 ReplicationID) { Type* Item = reinterpret_cast<Type*>(FastArrayItem); Item->ReplicationID = ReplicationID; Item->MostRecentArrayReplicationKey = Params.ReadArrayReplicationKey; Item->ReplicationKey++; } }
1683 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_NetSerializeFastArray_DeltaStruct, GUseDetailedScopeCounters)
1685 Объявляет — class UScriptStruct* InnerStruct = Type::StaticStruct();
1687 Объявляет — TFastArraySerializeHelper<Type, SerializerType> Helper{ InnerStruct, Items, ArraySerializer, Parms };
1694 Объявляет — FFastArrayDeltaSerializeParams DeltaSerializeParams{ Parms, ArraySerializer, FFastArrayItemCallbackHelper::PreReplicatedRemove, FFastArrayItemCallbackHelper::PostReplicatedAdd, FFastArrayItemCallbackHelper::PostReplicatedChange, FFastArrayItemCallbackHelper::ReceivedItem, };
1706 Вызывает Helper.ConditionalRebuildItemMap()
1708 Если (Parms.GatherGuidReferences)
1710   Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize_DeltaSerializeStruct for %ls. %ls. GatherGuidReferences", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1711   Вызывает Parms.NetSerializeCB->GatherGuidReferencesForFastArray(DeltaSerializeParams)
1712   Возвращает true
1714 Иначе
1714   Если (Parms.MoveGuidToUnmapped)
1716     Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize_DeltaSerializeStruct for %ls. %ls. MoveGuidToUnmapped", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1717     Возвращает Parms.NetSerializeCB->MoveGuidToUnmappedForFastArray(DeltaSerializeParams)
1719   Иначе
1719     Если (Parms.bUpdateUnmappedObjects)
1721       Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize_DeltaSerializeStruct for %ls. %ls. UpdateUnmappedObjects", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1723       Объявляет — TArray<int32, TInlineAllocator<8>> ChangedIndices;
1725       Записывает в DeltaSerializeParams.ReadChangedElements значение &ChangedIndices
1727       Вызывает Parms.NetSerializeCB->UpdateUnmappedGuidsForFastArray(DeltaSerializeParams)
1729       Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1730         Если (Parms.bCallFastArrayClientCallbacks)
1730           Операция — 
1733       Если (Parms.bOutSomeObjectsWereMapped)
1735         Вызывает ArraySerializer.PostReplicatedChange(ChangedIndices, Items.Num())
1736         Вызывает Helper.CallPostReplicatedReceiveOrNot(Items.Num())
1740       Возвращает true
1742     Иначе
1742       Если (Parms.Writer)
1744         Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize_DeltaSerializeStruct for %ls. %ls. Writing", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1749         Вызывает check(Parms.Struct)
1750         Объявляет — FBitWriter& Writer = *Parms.Writer;
1753         Объявляет — TMap<int32, int32>* OldItemMap = nullptr;
1754         Объявляет — int32 BaseReplicationKey = INDEX_NONE;
1758         Объявляет — uint32 OldChangelistHistory = 0;
1759         Объявляет — uint32 OldLastAckedHistory = 0;
1762         Если (Parms.OldState)
1764           Записывает в OldItemMap значение &((FNetFastTArrayBaseState*)Parms.OldState)->IDToCLMap
1765           Записывает в BaseReplicationKey значение ((FNetFastTArrayBaseState*)Parms.OldState)->ArrayReplicationKey
1766           Записывает в OldChangelistHistory значение Parms.OldState->GetChangelistHistory()
1767           Записывает в OldLastAckedHistory значение Parms.OldState->GetLastAckedHistory()
1769           Если (!Helper.ConditionalCreateNewDeltaState(*OldItemMap, BaseReplicationKey))
1771             Возвращает false
1776         Объявляет — FNetFastTArrayBaseState* NewState = new FNetFastTArrayBaseState();
1778         Вызывает check(Parms.NewState)
1780         Записывает в *Parms.NewState значение MakeShareable(NewState)
1781         Записывает в NewState->ArrayReplicationKey значение ArraySerializer.ArrayReplicationKey
1783         Объявляет — TMap<int32, int32>& NewItemMap = NewState->IDToCLMap;
1785         Объявляет — FFastArraySerializerHeader Header{ ArraySerializer.ArrayReplicationKey, BaseReplicationKey, 0 };
1791         Объявляет — TArray<FFastArraySerializer_FastArrayDeltaSerialize_FIdxIDPair, TInlineAllocator<8>> ChangedElements;
1794         Если (Parms.bIsInitializingBaseFromDefault)
1796           Вызывает Helper.BuildChangedAndDeletedBuffersFromDefault(NewItemMap, ChangedElements)
1798         Иначе
1800           Вызывает Helper.BuildChangedAndDeletedBuffers(NewItemMap, OldItemMap, ChangedElements, Header.DeletedIndices)
1803           Записывает в NewState->ArrayReplicationKey значение ArraySerializer.ArrayReplicationKey
1813         Записывает в Header.NumChanged значение ChangedElements.Num()
1814         Вызывает Helper.WriteDeltaHeader(Header)
1816         Вызывает NewState->SetChangelistHistory(OldChangelistHistory)
1817         Вызывает NewState->SetLastAckedHistory(OldLastAckedHistory)
1819         Записывает в DeltaSerializeParams.WriteChangedElements значение &ChangedElements
1820         Записывает в DeltaSerializeParams.WriteBaseState значение NewState
1822         Возвращает Parms.NetSerializeCB->NetDeltaSerializeForFastArray(DeltaSerializeParams)
1824       Иначе
1826         Вызывает UE_LOGF(LogNetFastTArray, Log, "FastArrayDeltaSerialize_DeltaSerializeStruct for %ls. %ls. Reading", *InnerStruct->GetName(), *InnerStruct->GetOwnerStruct()->GetName())
1831         Вызывает check(Parms.Reader)
1832         Объявляет — FBitReader& Reader = *Parms.Reader;
1834         Объявляет — FFastArraySerializerHeader Header;
1835         Если (!Helper.ReadDeltaHeader(Header))
1837           Возвращает false
1840         Объявляет — const int32 OldNumItems = Items.Num();
1841         Объявляет — TArray<int32, TInlineAllocator<8>> ChangedIndices;
1842         Объявляет — TArray<int32, TInlineAllocator<8>> AddedIndices;
1844         Записывает в DeltaSerializeParams.ReadAddedElements значение &AddedIndices
1845         Записывает в DeltaSerializeParams.ReadChangedElements значение &ChangedIndices
1846         Записывает в DeltaSerializeParams.ReadNumChanged значение Header.NumChanged
1847         Записывает в DeltaSerializeParams.ReadArrayReplicationKey значение Header.ArrayReplicationKey
1849         Если (!Parms.NetSerializeCB->NetDeltaSerializeForFastArray(DeltaSerializeParams))
1851           Возвращает false
1858         Вызывает Helper.template PostReceiveCleanup<>(Header, ChangedIndices, AddedIndices, ArraySerializer.GuidReferencesMap_StructDelta)
1860         Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1861           Если (Parms.bCallFastArrayClientCallbacks)
1861             Операция — 
1864         Вызывает Helper.CallPostReplicatedReceiveOrNot(OldNumItems)
1868 Возвращает true
```

<a id="sym-1486691"></a>

## FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs::FFastArrayItemCallbackHelper::PreReplicatedRemove

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 1659 · function

```
void FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs::FFastArrayItemCallbackHelper::PreReplicatedRemove(void * FastArrayItem,const struct FFastArrayDeltaSerializeParams & Params)
```

AST · строки 1659–1662

```
1661 Вызывает reinterpret_cast<Type*>(FastArrayItem)->PreReplicatedRemove(static_cast<SerializerType&>(Params.ArraySerializer))
```

<a id="sym-1486692"></a>

## FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs::FFastArrayItemCallbackHelper::PostReplicatedAdd

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 1664 · function

```
void FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs::FFastArrayItemCallbackHelper::PostReplicatedAdd(void * FastArrayItem,const struct FFastArrayDeltaSerializeParams & Params)
```

AST · строки 1664–1667

```
1666 Вызывает reinterpret_cast<Type*>(FastArrayItem)->PostReplicatedAdd(static_cast<SerializerType&>(Params.ArraySerializer))
```

<a id="sym-1486693"></a>

## FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs::FFastArrayItemCallbackHelper::PostReplicatedChange

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 1669 · function

```
void FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs::FFastArrayItemCallbackHelper::PostReplicatedChange(void * FastArrayItem,const struct FFastArrayDeltaSerializeParams & Params)
```

AST · строки 1669–1672

```
1671 Вызывает reinterpret_cast<Type*>(FastArrayItem)->PostReplicatedChange(static_cast<SerializerType&>(Params.ArraySerializer))
```

<a id="sym-1486694"></a>

## FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs::FFastArrayItemCallbackHelper::ReceivedItem

Source/Runtime/Net/Core/Classes/Net/Serialization/FastArraySerializer.h, строка 1674 · function

```
void FFastArraySerializer::FastArrayDeltaSerialize_DeltaSerializeStructs::FFastArrayItemCallbackHelper::ReceivedItem(void * FastArrayItem,const FFastArrayDeltaSerializeParams & Params,const uint32 ReplicationID)
```

AST · строки 1674–1680

```
1676 Объявляет — Type* Item = reinterpret_cast<Type*>(FastArrayItem);
1677 Записывает в Item->ReplicationID значение ReplicationID
1678 Записывает в Item->MostRecentArrayReplicationKey значение Params.ReadArrayReplicationKey
1679 Операция — Item->ReplicationKey++
```

<a id="sym-1486695"></a>

## FNetAnalyticsData::FNetAnalyticsData

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 18 · function

```
FNetAnalyticsData::FNetAnalyticsData()
```

AST · строки 18–21

```
19 Инициализирует — : Aggregator(nullptr)
20 Пустое тело функции.
```

<a id="sym-1486696"></a>

## FNetAnalyticsData::~FNetAnalyticsData

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 23 · prototype

```
FNetAnalyticsData::~FNetAnalyticsData()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1486697"></a>

## FNetAnalyticsData::InternalSendAnalytics

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 25 · function

```
void FNetAnalyticsData::InternalSendAnalytics()
```

Передаёт управление SendAnalytics без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает SendAnalytics()
```

<a id="sym-1486698"></a>

## FThreadedNetAnalyticsData::FThreadedNetAnalyticsData

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 35 · function

```
FThreadedNetAnalyticsData::FThreadedNetAnalyticsData()
```

AST · строки 35–39

```
36 Инициализирует — : FNetAnalyticsData() , bReadyToSend(false)
38 Пустое тело функции.
```

<a id="sym-1486699"></a>

## FThreadedNetAnalyticsData::InternalSendAnalytics

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 41 · function

```
void FThreadedNetAnalyticsData::InternalSendAnalytics()
```

Выполняет присваивание bReadyToSend из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в bReadyToSend значение true
```

<a id="sym-1486700"></a>

## FThreadedNetAnalyticsData::NotifyFinalRelease

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 46 · function

```
void FThreadedNetAnalyticsData::NotifyFinalRelease()
```

AST · строки 46–52

```
48 Если (bReadyToSend)
50   Вызывает SendAnalytics()
```

<a id="sym-1486701"></a>

## FNetAnalyticsAggregator::FNetAnalyticsAggregator

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 60 · function

```
FNetAnalyticsAggregator::FNetAnalyticsAggregator(TSharedPtr<IAnalyticsProvider> InProvider,FName InNetDriverName)
```

AST · строки 60–68

```
61 Инициализирует — : AnalyticsProvider(InProvider) , NetDriverName(InNetDriverName) , AnalyticsDataMap() , AnalyticsDataTypeMap() , AnalyticsDataConfigMap() , bSentAnalytics(false)
67 Пустое тело функции.
```

<a id="sym-1486702"></a>

## FNetAnalyticsAggregator::Init

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 70 · function

```
void FNetAnalyticsAggregator::Init()
```

AST · строки 70–75

```
72 Операция — GNetAnalyticsCounter++
74 Вызывает InitConfig()
```

<a id="sym-1486703"></a>

## FNetAnalyticsAggregator::InitConfig

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 77 · function

```
void FNetAnalyticsAggregator::InitConfig()
```

AST · строки 77–104

```
79 Объявляет — UClass* ClassRef = UNetAnalyticsAggregatorConfig::StaticClass();
80 Объявляет — UNetAnalyticsAggregatorConfig* CurConfig = FindObject<UNetAnalyticsAggregatorConfig>(ClassRef, *NetDriverName.ToString());
82 Если (CurConfig == nullptr)
84   Записывает в CurConfig значение NewObject<UNetAnalyticsAggregatorConfig>(ClassRef, NetDriverName)
87 Вызывает AnalyticsDataConfigMap.Empty()
91 Вызывает UE_CLOGF(AnalyticsDataMap.Num() > 0, LogNetCore, Warning, "Net Analytics hotfixed while already active. Analytics hotfix changes may not be applied correctly.")
94 Если (CurConfig != nullptr)
96   Перебор — for (const FNetAnalyticsDataConfig& CurEntry : CurConfig->NetAnalyticsData)
98     Вызывает AnalyticsDataConfigMap.Add(CurEntry.DataName, CurEntry.bEnabled)
100     Вызывает UE_LOGF(LogNetCore, Log, "Adding NetAnalyticsData: %ls, bEnabled: %i", *CurEntry.DataName.ToString(), CurEntry.bEnabled)
```

<a id="sym-1486704"></a>

## FNetAnalyticsAggregator::RegisterAnalyticsData_Internal

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 106 · function

```
TNetAnalyticsDataPtr<> FNetAnalyticsAggregator::RegisterAnalyticsData_Internal(TNetAnalyticsDataRef<> InData,const FName & InDataName,FString InTypeName)
```

AST · строки 106–138

```
109 Объявляет — TNetAnalyticsDataPtr<> Result;
110 Объявляет — bool* bEnabled = AnalyticsDataConfigMap.Find(InDataName);
112 Если (bEnabled != nullptr && *bEnabled)
114   Объявляет — FString* TypeVal = AnalyticsDataTypeMap.Find(InDataName);
116   Если (TypeVal == nullptr)
118     Вызывает AnalyticsDataTypeMap.Add(InDataName, InTypeName)
120   Иначе
122     Вызывает check(*TypeVal == InTypeName)
125   Объявляет — TNetAnalyticsDataRef<>* Found = AnalyticsDataMap.Find(InDataName);
127   Записывает в Result значение Found != nullptr ? *Found : AnalyticsDataMap.Add(InDataName, InData)
129   Записывает в InData->Aggregator значение this
131 Иначе
131   Если (bEnabled == nullptr)
133     Вызывает UE_LOGF(LogNetCore, Error, "NetAnalyticsData type '%ls' must be added to NetAnalyticsAggregatorConfig, for NetDriverName: %ls.", *InDataName.ToString(), *NetDriverName.ToString())
137 Возвращает Result
```

<a id="sym-1486705"></a>

## FNetAnalyticsAggregator::SendAnalytics

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 140 · function

```
void FNetAnalyticsAggregator::SendAnalytics()
```

AST · строки 140–151

```
142 Если (!bSentAnalytics)
144   Цикл — for (TMap<FName, TNetAnalyticsDataRef<>>::TConstIterator It(AnalyticsDataMap); It; ++It)
146     Вызывает It.Value()->InternalSendAnalytics()
149   Записывает в bSentAnalytics значение true
```

<a id="sym-1486706"></a>

## FNetAnalyticsAggregator::SetAnalyticsAppender

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 153 · function

```
void FNetAnalyticsAggregator::SetAnalyticsAppender(FAnalyticsAppender AppenderFunction)
```

Выполняет присваивание AnalyticsAppender из AppenderFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в AnalyticsAppender значение AppenderFunction
```

<a id="sym-1486707"></a>

## FNetAnalyticsAggregator::AppendGameInstanceAttributes

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalytics.cpp, строка 158 · function

```
void FNetAnalyticsAggregator::AppendGameInstanceAttributes(TArray<FAnalyticsEventAttribute> & OutAttributes)
```

AST · строки 158–164

```
160 Если (AnalyticsAppender)
162   Вызывает AnalyticsAppender(OutAttributes)
```

<a id="sym-1486708"></a>

## UNetAnalyticsAggregatorConfig::UNetAnalyticsAggregatorConfig

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalyticsAggregatorConfig.cpp, строка 11 · function

```
UNetAnalyticsAggregatorConfig::UNetAnalyticsAggregatorConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1486709"></a>

## UNetAnalyticsAggregatorConfig::OverridePerObjectConfigSection

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetAnalyticsAggregatorConfig.cpp, строка 16 · function

```
void UNetAnalyticsAggregatorConfig::OverridePerObjectConfigSection(FString & SectionName)
```

AST · строки 16–19

```
18 Записывает в SectionName значение GetName() + TEXT(" ") + GetClass()->GetName()
```

<a id="sym-1486710"></a>

## UE::Net::FBinnedMovingValueBase::FBinnedMovingValueBase

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 15 · function

```
UE::Net::FBinnedMovingValueBase::FBinnedMovingValueBase(const TArrayView<FBin> InBins,double InTimePerBin,EBinnedValueMode InMode)
```

AST · строки 15–21

```
16 Инициализирует — : BinsView(InBins) , TimePerBin(InTimePerBin) , BinRange(InBins.Num() * InTimePerBin) , SampleMode(InMode)
20 Пустое тело функции.
```

<a id="sym-1486711"></a>

## UE::Net::FBinnedMovingValueBase::Reset

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 23 · function

```
void UE::Net::FBinnedMovingValueBase::Reset()
```

AST · строки 23–34

```
25 Перебор — for (FBin& CurBin : BinsView)
27   Записывает в CurBin значение {}
30 Записывает в FirstBinIndex значение INDEX_NONE
31 Записывает в LastWrittenBinIndex значение INDEX_NONE
32 Записывает в TotalSum значение 0.0
33 Записывает в TotalCount значение 0
```

<a id="sym-1486712"></a>

## UE::Net::FBinnedMovingValueBase::AddMeasurement_Implementation

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 36 · function

```
void UE::Net::FBinnedMovingValueBase::AddMeasurement_Implementation(double TimeVal,double Value,TOptional<double> & OutSample)
```

AST · строки 36–59

```
38 Объявляет — const double BinnedTimeVal = TimeVal - (FMath::FloorToDouble(TimeVal / BinRange) * BinRange);
39 Объявляет — const int32 BinIdx = FMath::Min(static_cast<int32>(FMath::FloorToDouble(BinnedTimeVal / TimePerBin)), BinsView.Num()-1);
41 Если (!BinsView.IsValidIndex(BinIdx))
43   Завершает вызов без значения
47 Если (BinIdx != LastWrittenBinIndex)
49   Вызывает ResetNewAndSkippedBins(BinIdx, OutSample)
52 Объявляет — FBin& CurBin = BinsView[BinIdx];
54 Обновляет CurBin.Sum операцией += с Value
55 Операция — CurBin.Count++
57 Обновляет TotalSum операцией += с Value
58 Операция — TotalCount++
```

<a id="sym-1486713"></a>

## UE::Net::FBinnedMovingValueBase::GetSample

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 61 · function

```
double UE::Net::FBinnedMovingValueBase::GetSample() const
```

AST · строки 61–64

```
63 Возвращает (SampleMode == EBinnedValueMode::MovingSum ? TotalSum : (TotalSum / (double)TotalCount))
```

<a id="sym-1486714"></a>

## UE::Net::FBinnedMovingValueBase::ResetNewAndSkippedBins

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 66 · function

```
void UE::Net::FBinnedMovingValueBase::ResetNewAndSkippedBins(int32 BinIdx,TOptional<double> & OutSample)
```

AST · строки 66–107

```
68 Если (UNLIKELY(LastWrittenBinIndex == INDEX_NONE))
70   Записывает в FirstBinIndex значение BinIdx
72 Иначе
74   Объявляет — auto BinDecrement = [&](int32 BinDecIndex) -> int32 { return (BinDecIndex == 0 ? BinsView.Num() : BinDecIndex) - 1; };
80   Цикл — for (int32 ResetIdx=BinDecrement(BinIdx); ResetIdx!=LastWrittenBinIndex; ResetIdx=BinDecrement(ResetIdx))
82     Если (ResetIdx == FirstBinIndex)
84       Записывает в OutSample значение GetSample()
87     Объявляет — FBin& ResetBin = BinsView[ResetIdx];
89     Обновляет TotalSum операцией -= с ResetBin.Sum
90     Обновляет TotalCount операцией -= с ResetBin.Count
91     Записывает в ResetBin значение {}
94   Если (BinIdx == FirstBinIndex)
96     Записывает в OutSample значение GetSample()
100 Объявляет — FBin& CurBin = BinsView[BinIdx];
102 Обновляет TotalSum операцией -= с CurBin.Sum
103 Обновляет TotalCount операцией -= с CurBin.Count
104 Записывает в CurBin значение {}
106 Записывает в LastWrittenBinIndex значение BinIdx
```

<a id="sym-1486715"></a>

## UE::Net::FBinnedMovingValueBase::ResetNewAndSkippedBins::__anoncbb27d2d0102

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 75 · function

```
int32 UE::Net::FBinnedMovingValueBase::ResetNewAndSkippedBins::__anoncbb27d2d0102(int32 BinDecIndex)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&]
76 Возвращает (BinDecIndex == 0 ? BinsView.Num() : BinDecIndex) - 1
```

<a id="sym-1486716"></a>

## UE::Net::FSampleMinMaxAvg::AddSample_Internal

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 114 · function

```
void UE::Net::FSampleMinMaxAvg::AddSample_Internal(double Value)
```

AST · строки 114–119

```
116 Записывает в CurrentValue значение Value
117 Обновляет TotalSum операцией += с Value
118 Операция — TotalCount++
```

<a id="sym-1486717"></a>

## UE::Net::FSampleMinMaxAvg::Reset

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 121 · function

```
void UE::Net::FSampleMinMaxAvg::Reset()
```

AST · строки 121–128

```
123 Записывает в MinValue значение std::numeric_limits<double>::max()
124 Записывает в MaxValue значение std::numeric_limits<double>::min()
125 Записывает в CurrentValue значение 0.0
126 Записывает в TotalSum значение 0.0
127 Записывает в TotalCount значение 0
```

<a id="sym-1486718"></a>

## FBinnedMovingValueTest::RunTest

Source/Runtime/Net/Core/Private/Net/Core/Analytics/NetStatsUtils.cpp, строка 142 · function

```
bool FBinnedMovingValueTest::RunTest(const FString & Parameters)
```

AST · строки 142–163

```
144 Объявляет — using namespace UE::Net;
146 Объявляет — TSampleMinMaxAvg<EMinMaxValueMode::PerSample> DeltaStats;
147 Объявляет — TDeltaBinnedMovingSum<decltype(DeltaStats), TBinParms::NumBins(6)> DeltaTest{TBinParms::TimePerBin(10.0)};
150 Объявляет — const double MarginOfError = 250.0 / 6.0;
152 Вызывает DeltaTest.SetConsumer(&DeltaStats)
154 Цикл — for (double TimeVal = 60.0, TotalVal = 0.0; TimeVal <= 360.0; TimeVal += 3.0, TotalVal += 12.5)
156   Вызывает DeltaTest.AddMeasurement(TimeVal, TotalVal)
159 Вызывает TestTrue(TEXT("Moving sum test of 250 delta per minute failed"), (250.0 - DeltaTest.GetSample()) < MarginOfError)
160 Вызывает TestTrue(TEXT("DeltaStats output from moving sum test of 250 delta per minute failed"), (250.0 - DeltaStats.GetAvg()) < MarginOfError)
162 Возвращает true
```

<a id="sym-1486719"></a>

## FRPCDoSAnalyticsVars::FRPCDoSAnalyticsVars

Source/Runtime/Net/Core/Private/Net/Core/Analytics/RPCDoSDetectionAnalytics.cpp, строка 28 · function

```
FRPCDoSAnalyticsVars::FRPCDoSAnalyticsVars()
```

AST · строки 28–32

```
29 Инициализирует — : RPCTrackingAnalytics() , MaxRPCAnalytics(CVarRPCDoSAnalyticsMaxRPCs.GetValueOnAnyThread())
31 Пустое тело функции.
```

<a id="sym-1486720"></a>

## FRPCDoSAnalyticsVars::operator ==

Source/Runtime/Net/Core/Private/Net/Core/Analytics/RPCDoSDetectionAnalytics.cpp, строка 34 · function

```
bool FRPCDoSAnalyticsVars::operator ==(const FRPCDoSAnalyticsVars & A) const
```

AST · строки 34–40

```
36 Возвращает PlayerIP == A.PlayerIP && PlayerUID == A.PlayerUID && MaxSeverityIndex == A.MaxSeverityIndex && MaxSeverityCategory == A.MaxSeverityCategory && MaxAnalyticsSeverityIndex == A.MaxAnalyticsSeverityIndex && MaxAnalyticsSeverityCategory == A.MaxAnalyticsSeverityCategory && RPCTrackingAnalytics == A.RPCTrackingAnalytics && MaxPlayerSeverity == A.MaxPlayerSeverity
```

<a id="sym-1486721"></a>

## FRPCDoSAnalyticsVars::CommitAnalytics

Source/Runtime/Net/Core/Private/Net/Core/Analytics/RPCDoSDetectionAnalytics.cpp, строка 42 · function

```
void FRPCDoSAnalyticsVars::CommitAnalytics(FRPCDoSAnalyticsVars & AggregatedData)
```

AST · строки 42–91

```
44 Если (MaxSeverityIndex > AggregatedData.MaxSeverityIndex)
46   Записывает в AggregatedData.MaxSeverityIndex значение MaxSeverityIndex
47   Записывает в AggregatedData.MaxSeverityCategory значение MaxSeverityCategory
50 Если (MaxAnalyticsSeverityIndex > AggregatedData.MaxAnalyticsSeverityIndex)
52   Записывает в AggregatedData.MaxAnalyticsSeverityIndex значение MaxAnalyticsSeverityIndex
53   Записывает в AggregatedData.MaxAnalyticsSeverityCategory значение MaxAnalyticsSeverityCategory
57 Объявляет — TArray<TSharedPtr<FRPCAnalytics>>& AggRPCTrackingAnalytics = AggregatedData.RPCTrackingAnalytics;
58 Вызывает AggRPCTrackingAnalytics.Append(RPCTrackingAnalytics)
60 Вызывает AggRPCTrackingAnalytics.Sort( [](const TSharedPtr<FRPCAnalytics>& A, const TSharedPtr<FRPCAnalytics>& B) { return A->MaxTimePerSec > B->MaxTimePerSec; })
66 Объявляет — const int32 MaxSize = AggregatedData.MaxRPCAnalytics;
68 Если (AggRPCTrackingAnalytics.Num() > MaxSize)
70   Вызывает AggRPCTrackingAnalytics.SetNum(MaxSize)
74 Если (MaxAnalyticsSeverityIndex != 0)
76   Объявляет — TArray<FMaxRPCDoSEscalation>& AggMaxPlayerSeverity = AggregatedData.MaxPlayerSeverity;
77   Объявляет — int32 SeverityInsertIdx = 0;
79   Цикл — for (; SeverityInsertIdx<AggMaxPlayerSeverity.Num(); SeverityInsertIdx++)
81     Если (AggMaxPlayerSeverity[SeverityInsertIdx].MaxAnalyticsSeverityIndex < MaxAnalyticsSeverityIndex)
83       Выходит из ближайшего цикла или switch — break;
87   Вызывает AggMaxPlayerSeverity.Insert({PlayerIP, PlayerUID, MaxSeverityIndex, MaxSeverityCategory, MaxAnalyticsSeverityIndex, MaxAnalyticsSeverityCategory}, SeverityInsertIdx)
```

<a id="sym-1486722"></a>

## FRPCDoSAnalyticsVars::CommitAnalytics::__anon7d7ea2580102

Source/Runtime/Net/Core/Private/Net/Core/Analytics/RPCDoSDetectionAnalytics.cpp, строка 62 · function

```
FRPCDoSAnalyticsVars::CommitAnalytics::__anon7d7ea2580102(const TSharedPtr<FRPCAnalytics>& A, const TSharedPtr<FRPCAnalytics>& B)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает A->MaxTimePerSec > B->MaxTimePerSec
```

<a id="sym-1486723"></a>

## FRPCDoSAnalyticsData::SetAnalyticsSender

Source/Runtime/Net/Core/Private/Net/Core/Analytics/RPCDoSDetectionAnalytics.cpp, строка 98 · function

```
void FRPCDoSAnalyticsData::SetAnalyticsSender(TSharedPtr<FRPCDoSAnalyticsSender> InSender)
```

Выполняет присваивание AnalyticsSender из InSender. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в AnalyticsSender значение InSender
```

<a id="sym-1486724"></a>

## FRPCDoSAnalyticsData::GetVars

Source/Runtime/Net/Core/Private/Net/Core/Analytics/RPCDoSDetectionAnalytics.cpp, строка 103 · function

```
FRPCDoSAnalyticsVars * FRPCDoSAnalyticsData::GetVars()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 103–106

```
105 Возвращает this
```

<a id="sym-1486725"></a>

## FRPCDoSAnalyticsData::SendAnalytics

Source/Runtime/Net/Core/Private/Net/Core/Analytics/RPCDoSDetectionAnalytics.cpp, строка 108 · function

```
void FRPCDoSAnalyticsData::SendAnalytics()
```

AST · строки 108–114

```
110 Если (AnalyticsSender.IsValid())
112   Вызывает AnalyticsSender->SendAnalytics(Aggregator, this)
```

<a id="sym-1486726"></a>

## FRPCDoSAnalyticsData::FireEvent_ServerRPCDoSEscalation

Source/Runtime/Net/Core/Private/Net/Core/Analytics/RPCDoSDetectionAnalytics.cpp, строка 116 · function

```
void FRPCDoSAnalyticsData::FireEvent_ServerRPCDoSEscalation(int32 SeverityIndex,const FString & SeverityCategory,int32 WorstCountPerSec,double WorstTimePerSec,const FString & InPlayerIP,const FString & InPlayerUID,const TArray<FName> & InRPCGroup,double InRPCGroupTime)
```

AST · строки 116–125

```
120 Если (AnalyticsSender.IsValid())
122   Вызывает AnalyticsSender->FireEvent_ServerRPCDoSEscalation(Aggregator, this, SeverityIndex, SeverityCategory, WorstCountPerSec, WorstTimePerSec, InPlayerIP, InPlayerUID, InRPCGroup, InRPCGroupTime)
```

<a id="sym-1486727"></a>

## FEscalationState::ValidateConfigInternal

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 14 · function

```
void FEscalationState::ValidateConfigInternal()
```

AST · строки 14–22

```
16 Вызывает Super::ValidateConfigInternal()
18 Если (AutoEscalateTime > 0 && AutoEscalateTime < CooloffTime)
20   Вызывает UE_LOGF(LogNetCore, Warning, "FEscalationState: AutoEscalateTime must be larger than CooloffTime.")
```

<a id="sym-1486728"></a>

## FEscalationState::ValidateTimePeriod

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 24 · function

```
void FEscalationState::ValidateTimePeriod(int8 & Value,const TCHAR * PropertyName,EValidateTime Requirement)
```

AST · строки 24–36

```
26 Объявляет — const int8 BaseValue = (Requirement == EValidateTime::MustBeSet) ? 1 : 0;
28 Если (Value < BaseValue || Value > 16)
30   Вызывает UE_LOGF(LogNetCore, Warning, "FEscalationState: %ls '%i' must be between %i and 16. Clamping.", PropertyName, Value, BaseValue)
33   Объявляет — constexpr int8 MaxValue = 16;
34   Записывает в Value значение FMath::Clamp(Value, BaseValue, MaxValue)
```

<a id="sym-1486729"></a>

## FEscalationState::IsDormant

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 38 · function

```
bool FEscalationState::IsDormant() const
```

AST · строки 38–41

```
40 Возвращает bDormant
```

<a id="sym-1486730"></a>

## FEscalationState::GetHighestTimePeriod

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 43 · function

```
int8 FEscalationState::GetHighestTimePeriod() const
```

AST · строки 43–46

```
45 Возвращает HighestTimePeriod
```

<a id="sym-1486731"></a>

## FEscalationState::GetAllTimePeriods

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 48 · function

```
const TArray<int8> & FEscalationState::GetAllTimePeriods() const
```

Границы Ctags · строки 48–51

```
50 Возвращает AllTimePeriods
```

<a id="sym-1486732"></a>

## UE::Net::LexToString

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 69 · function

```
const TCHAR * UE::Net::LexToString(EEscalateReason Reason)
```

AST · строки 69–85

```
71 Выбор ветви — switch (Reason)
73   Ветка EEscalateReason::QuotaLimit
74     Возвращает TEXT("QuotaLimit")
76   Ветка EEscalateReason::AutoEscalate
77     Возвращает TEXT("AutoEscalate")
79   Ветка EEscalateReason::Deescalate
80     Возвращает TEXT("Deescalate")
82   Ветка default
83     Возвращает TEXT("Unknown")
```

<a id="sym-1486733"></a>

## UE::Net::FEscalationManager::FEscalationManager

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 92 · function

```
UE::Net::FEscalationManager::FEscalationManager(FEscalationManagerParms Parms)
```

AST · строки 92–103

```
93 Инициализирует — : NumCounters(Parms.NumCounters) , State(Parms.StateStruct, Parms.StateMemory) , RegisteredCounters(Parms.RegisteredCountersCache)
98 Операция — static_assert(UE_ARRAY_COUNT(CountersPerPeriodHistory) == 16, "Constructor brace-enclosed initializer must be updated for CountersPerPeriodHistory");
101 Вызывает check(NumCounters > 0)
102 Вызывает check(State.IsValid())
```

<a id="sym-1486734"></a>

## UE::Net::FEscalationManager::InitParms

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 105 · function

```
void UE::Net::FEscalationManager::InitParms(FEscalationManagerInitParms Parms)
```

AST · строки 105–114

```
107 Записывает в FrameCounters значение Parms.FrameCounters
108 Записывает в SecondCounters значение Parms.SecondCounters
110 Цикл — for (int32 PeriodIdx=0; PeriodIdx<UE_ARRAY_COUNT(CountersPerPeriodHistory); PeriodIdx++)
112   Записывает в CountersPerPeriodHistory[PeriodIdx] значение MakeArrayView(&Parms.CountersPerPeriodHistoryAlloc[PeriodIdx * NumCounters], NumCounters)
```

<a id="sym-1486735"></a>

## UE::Net::FEscalationManager::InitConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 116 · function

```
void UE::Net::FEscalationManager::InitConfig(FStateConfigParms ConfigParms)
```

AST · строки 116–156

```
118 Вызывает check(FCString::Strlen(ConfigParms.ConfigSection) > 0)
120 Записывает в BaseConfig значение CastChecked<UEscalationManagerConfig>(UStatePerObjectConfig::Get(ConfigParms))
122 Записывает в bEnabled значение BaseConfig->bEnabled
125 Если (bEnabled)
127   Объявляет — const TArray<TStructOnScope<FEscalationState>>& EscalationSeverityState = BaseConfig->EscalationSeverityState;
128   Объявляет — const int32 HighestHistoryRequirement = GetHighestHistoryRequirement();
130   Если (EscalationSeverityState.Num() > 0)
132     Вызывает UStatePerObjectConfig::ApplyState(EscalationSeverityState[ActiveState], State.Get())
134     Вызывает CountersPerSecHistoryAlloc.SetNum(HighestHistoryRequirement * NumCounters)
135     Вызывает CountersPerSecHistory.SetNum(HighestHistoryRequirement)
137     Цикл — for (int32 CurHistoryIdx=0; CurHistoryIdx<HighestHistoryRequirement; CurHistoryIdx++)
139       Объявляет — FEscalationCounter* CurAllocPtr = &CountersPerSecHistoryAlloc[CurHistoryIdx * NumCounters];
141       Записывает в CountersPerSecHistory[CurHistoryIdx] значение MakeArrayView(CurAllocPtr, NumCounters)
144     Если (NotifySeverityUpdate)
146       Вызывает NotifySeverityUpdate(*State.Get(), *State.Get(), ESeverityUpdate::Escalate)
149   Иначе
151     Вызывает UE_LOGF(LogNetCore, Warning, "Escalation Manager enabled, but no EscalationSeverity states specified! Disabling.")
153     Записывает в bEnabled значение false
```

<a id="sym-1486736"></a>

## UE::Net::FEscalationManager::UpdateSeverity

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 158 · function

```
EEscalateResult UE::Net::FEscalationManager::UpdateSeverity(ESeverityUpdate Update,EEscalateReason Reason,FString ReasonContext)
```

AST · строки 158–304

```
160 Объявляет — bool bEscalate = Update == ESeverityUpdate::Escalate || Update == ESeverityUpdate::AutoEscalate;
161 Объявляет — EEscalateResult ReturnVal = bEscalate ? EEscalateResult::Escalated : EEscalateResult::Deescalated;
162 Объявляет — const TArray<TStructOnScope<FEscalationState>>& EscalationSeverity = BaseConfig->EscalationSeverityState;
164 Объявляет — int8 NewStateIdx = static_cast<int8>(FMath::Clamp(ActiveState + (bEscalate ? 1 : -1), 0, EscalationSeverity.Num()-1));
166 Если (NewStateIdx != ActiveState)
168   Объявляет — const double CurTime = FPlatformTime::Seconds();
170   Если (bEscalate)
172     Записывает в LastMetEscalationConditions значение CurTime
174   Иначе
179     Объявляет — bool bCooloffReached = true;
181     Записывает в NewStateIdx значение ActiveState
183     Если (NewStateIdx > 0)
185       Объявляет — TArray<FEscalationCounter, TInlineAllocator<16 * 8>> WorkingPerPeriodAlloc;
186       Объявляет — TArrayView<FEscalationCounter> WorkingPerPeriodHistory[16];
188       Вызывает WorkingPerPeriodAlloc.SetNumUninitialized(NumCounters * UE_ARRAY_COUNT(WorkingPerPeriodHistory))
190       Цикл — for (int32 CounterIdx=0; CounterIdx<UE_ARRAY_COUNT(WorkingPerPeriodHistory); CounterIdx++)
192         Записывает в WorkingPerPeriodHistory[CounterIdx] значение MakeArrayView(&WorkingPerPeriodAlloc[CounterIdx * NumCounters], NumCounters)
195       Цикл с условием — while (bCooloffReached && NewStateIdx > 0)
197         Объявляет — const TStructOnScope<FEscalationState>& PrevState = EscalationSeverity[NewStateIdx-1];
198         Объявляет — const TStructOnScope<FEscalationState>& CurState = EscalationSeverity[NewStateIdx];
199         Объявляет — int32 CurStateCooloffTime = CurState->CooloffTime;
201         Вызывает check(CountersPerSecHistory.Num() >= CurStateCooloffTime)
203         Перебор — for (FEscalationCounter& CurCounterAlloc : WorkingPerPeriodAlloc)
205           Вызывает CurCounterAlloc.ResetCounters()
209         Цикл — for (int32 SecondsDelta=0; SecondsDelta<CurStateCooloffTime; SecondsDelta++)
211           Объявляет — const TArray<int8>& PrevStateTimePeriods = PrevState->GetAllTimePeriods();
212           Объявляет — int32 StartIdx = LastCountersPerSecHistoryIdx - SecondsDelta;
214           Записывает в StartIdx значение (StartIdx < 0 ? CountersPerSecHistory.Num() + StartIdx : StartIdx)
216           Вызывает check(StartIdx >= 0 && StartIdx < CountersPerSecHistory.Num())
218           Вызывает RecalculatePeriodHistory(PrevStateTimePeriods, WorkingPerPeriodHistory, StartIdx)
221           Если (PrevState->HasHitAnyQuota({RegisteredCounters, WorkingPerPeriodHistory, MakeArrayView(SecondCounters), MakeArrayView(FrameCounters), EQuotaType::DeescalateQuota}))
225             Если (NewStateIdx != ActiveState)
227               Записывает в LastMetEscalationConditions значение CurTime - (double)SecondsDelta
230             Записывает в bCooloffReached значение false
231             Выходит из ближайшего цикла или switch — break;
235         Если (bCooloffReached)
237           Операция — NewStateIdx--
244 Если (NewStateIdx != ActiveState)
246   Объявляет — const TStructOnScope<FEscalationState>& OldState = EscalationSeverity[ActiveState];
248   Цикл с условием — while (true)
250     Объявляет — const TStructOnScope<FEscalationState>& CurState = EscalationSeverity[NewStateIdx];
252     Записывает в ActiveState значение NewStateIdx
254     Вызывает UStatePerObjectConfig::ApplyState(CurState, State.Get())
256     Объявляет — const TArray<int8>& NeededTimePeriods = State->GetAllTimePeriods();
258     Вызывает RecalculatePeriodHistory(NeededTimePeriods, CountersPerPeriodHistory)
261     Если (!bEscalate && State->IsDormant())
263       Вызывает ResetAllCounters()
267     Если (bEscalate && State->HasHitAnyQuota({RegisteredCounters, CountersPerPeriodHistory, MakeArrayView(SecondCounters), MakeArrayView(FrameCounters), EQuotaType::EscalateQuota}))
270       Записывает в NewStateIdx значение static_cast<int8>(FMath::Clamp(ActiveState + 1, 0, EscalationSeverity.Num()-1))
272       Если (NewStateIdx == ActiveState)
274         Выходит из ближайшего цикла или switch — break;
277     Иначе
279       Выходит из ближайшего цикла или switch — break;
283   Если (NotifySeverityUpdate)
285     Вызывает NotifySeverityUpdate(*OldState.Get(), *State.Get(), Update)
288   Если (State->bLogEscalate)
290     Объявляет — const TStructOnScope<FEscalationState>& NewState = EscalationSeverity[NewStateIdx];
292     Вызывает UE_LOGF(LogNetCore, Warning, "Updated '%ls' severity state for '%ls' from '%ls' to '%ls' (Reason: %ls%ls)", ToCStr(NewState.GetStruct()->GetName()), ToCStr(ManagerContext), ToCStr(OldState->GetStateName()), ToCStr(NewState->GetStateName()), LexToString(Reason), ToCStr(!ReasonContext.IsEmpty() ? FString::Printf(TEXT(", %s"), *ReasonContext) : TEXT("")))
298 Иначе
300   Записывает в ReturnVal значение EEscalateResult::NoChange
303 Возвращает ReturnVal
```

<a id="sym-1486737"></a>

## UE::Net::FEscalationManager::TickRealtime

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 306 · function

```
void UE::Net::FEscalationManager::TickRealtime(double TimeSeconds)
```

AST · строки 306–377

```
308 Если (bEnabled)
311   Цикл — for (int32 CounterIdx=0; CounterIdx<FrameCounters.Num(); CounterIdx++)
313     Объявляет — FEscalationCounter& CurFrameCounter = FrameCounters[CounterIdx];
315     Вызывает SecondCounters[CounterIdx].AccumulateCounter(CurFrameCounter)
317     Вызывает CurFrameCounter.ResetCounters()
321   Если ((TimeSeconds - LastPerSecQuotaBegin) > 1.0)
325     Если (ActiveState > 0)
327       Объявляет — double ActiveStateTime = TimeSeconds - LastMetEscalationConditions;
328       Объявляет — const double& CooloffTime = State->CooloffTime;
329       Объявляет — const double& AutoEscalateTime = State->AutoEscalateTime;
330       Объявляет — bool bUpdatedState = false;
332       Если (CooloffTime > 0 && ActiveStateTime > CooloffTime)
334         Записывает в bUpdatedState значение UpdateSeverity(ESeverityUpdate::Deescalate, EEscalateReason::Deescalate) != EEscalateResult::NoChange
337       Если (!bUpdatedState && AutoEscalateTime > 0 && ActiveStateTime > AutoEscalateTime)
339         Вызывает UpdateSeverity(ESeverityUpdate::AutoEscalate, EEscalateReason::AutoEscalate)
348     Вызывает check(CountersPerSecHistory.Num() > 0)
350     Операция — LastCountersPerSecHistoryIdx++
351     Записывает в LastCountersPerSecHistoryIdx значение (LastCountersPerSecHistoryIdx >= CountersPerSecHistory.Num()) ? 0 : LastCountersPerSecHistoryIdx
354     Объявляет — int32 SecondCounterIdx = 0;
356     Перебор — for (FEscalationCounter& CurCounter : CountersPerSecHistory[LastCountersPerSecHistoryIdx])
358       Записывает в CurCounter значение SecondCounters[SecondCounterIdx]
360       Операция — SecondCounterIdx++
364     Записывает в LastPerSecQuotaBegin значение TimeSeconds
367     Перебор — for (FEscalationCounter& CurCounter : SecondCounters)
369       Вызывает CurCounter.ResetCounters()
372     Объявляет — const TArray<int8>& NeededTimePeriods = State->GetAllTimePeriods();
374     Вызывает RecalculatePeriodHistory(NeededTimePeriods, CountersPerPeriodHistory)
```

<a id="sym-1486738"></a>

## UE::Net::FEscalationManager::RecalculatePeriodHistory

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 379 · function

```
void UE::Net::FEscalationManager::RecalculatePeriodHistory(const TArray<int8> & InTimePeriods,TArrayView<FEscalationCounter> (& OutPerPeriodHistory)[16],int32 StartPerSecHistoryIdx)
```

AST · строки 379–412

```
382 Если (StartPerSecHistoryIdx == INDEX_NONE)
384   Записывает в StartPerSecHistoryIdx значение LastCountersPerSecHistoryIdx
387 Перебор — for (int8 PeriodSeconds : InTimePeriods)
389   Объявляет — const TArrayView<FEscalationCounter>& CurPeriod = OutPerPeriodHistory[PeriodSeconds-1];
391   Перебор — for (FEscalationCounter& CurCounter : CurPeriod)
393     Вызывает CurCounter.ResetCounters()
396   Цикл — for (int32 SecIdx=0; SecIdx<PeriodSeconds; SecIdx++)
398     Объявляет — int32 PerSecHistoryIdx = StartPerSecHistoryIdx - SecIdx;
400     Записывает в PerSecHistoryIdx значение (PerSecHistoryIdx < 0 ? CountersPerSecHistory.Num() + PerSecHistoryIdx : PerSecHistoryIdx)
402     Вызывает check(PerSecHistoryIdx >= 0 && PerSecHistoryIdx < CountersPerSecHistory.Num())
404     Цикл — for (int32 CounterIdx=0; CounterIdx<CurPeriod.Num(); CounterIdx++)
406       Объявляет — FEscalationCounter& CurCounter = CurPeriod[CounterIdx];
408       Вызывает CurCounter.AccumulateCounter(CountersPerSecHistory[PerSecHistoryIdx][CounterIdx])
```

<a id="sym-1486739"></a>

## UE::Net::FEscalationManager::GetHighestHistoryRequirement

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 414 · function

```
int32 UE::Net::FEscalationManager::GetHighestHistoryRequirement() const
```

AST · строки 414–431

```
416 Объявляет — int32 ReturnVal = 0;
418 Если (BaseConfig != nullptr)
420   Объявляет — const TArray<TStructOnScope<FEscalationState>>& EscalationSeverityState = BaseConfig->EscalationSeverityState;
422   Перебор — for (const TStructOnScope<FEscalationState>& CurSeverityConfig : EscalationSeverityState)
424     Объявляет — const int8 HighestTimePeriod = CurSeverityConfig->GetHighestTimePeriod();
426     Записывает в ReturnVal значение FMath::Max(ReturnVal, (int32)(CurSeverityConfig->CooloffTime + HighestTimePeriod))
430 Возвращает ReturnVal
```

<a id="sym-1486740"></a>

## UE::Net::FEscalationManager::ResetAllCounters

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 433 · function

```
void UE::Net::FEscalationManager::ResetAllCounters()
```

AST · строки 433–460

```
435 Перебор — for (FEscalationCounter& CurCounter : FrameCounters)
437   Вызывает CurCounter.ResetCounters()
440 Перебор — for (FEscalationCounter& CurCounter : SecondCounters)
442   Вызывает CurCounter.ResetCounters()
445 Перебор — for (const TArrayView<FEscalationCounter>& CurHistory : CountersPerSecHistory)
447   Перебор — for (FEscalationCounter& CurCounter : CurHistory)
449     Вызывает CurCounter.ResetCounters()
453 Перебор — for (const TArrayView<FEscalationCounter>& CurHistory : CountersPerPeriodHistory)
455   Перебор — for (FEscalationCounter& CurCounter : CurHistory)
457     Вызывает CurCounter.ResetCounters()
```

<a id="sym-1486741"></a>

## UE::Net::FEscalationManager::AddNewCounter_Internal

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 462 · function

```
int32 UE::Net::FEscalationManager::AddNewCounter_Internal(int32 Count,const TArrayView<FEscalationCounter> & CountersPerPeriodAlloc)
```

AST · строки 462–499

```
464 Объявляет — const int32 OldNumCounters = NumCounters;
465 Объявляет — const int32 NewNumCounters = OldNumCounters + Count;
467 Цикл — for (int32 PeriodIdx=UE_ARRAY_COUNT(CountersPerPeriodHistory)-1; PeriodIdx >= 0; PeriodIdx--)
469   Объявляет — TArrayView<FEscalationCounter>& CurView = CountersPerPeriodHistory[PeriodIdx];
470   Объявляет — TArrayView<FEscalationCounter> OldView = CurView;
472   Записывает в CurView значение MakeArrayView(&CountersPerPeriodAlloc[PeriodIdx * NewNumCounters], NewNumCounters)
475   Цикл — for (int32 ElementIdx=0; ElementIdx<OldNumCounters; ElementIdx++)
477     Записывает в CurView[ElementIdx] значение OldView[ElementIdx]
482 Объявляет — const int32 HighestHistoryRequirement = GetHighestHistoryRequirement();
484 Вызывает CountersPerSecHistoryAlloc.Reserve(CountersPerSecHistoryAlloc.Num() + (Count * HighestHistoryRequirement))
486 Цикл — for (int32 CurHistoryIdx=0; CurHistoryIdx<HighestHistoryRequirement; CurHistoryIdx++)
488   Объявляет — const int32 BaseIdx = CurHistoryIdx * NewNumCounters;
489   Объявляет — const int32 InsertIdx = BaseIdx + OldNumCounters;
491   Вызывает CountersPerSecHistoryAlloc.InsertDefaulted(InsertIdx, Count)
493   Записывает в CountersPerSecHistory[CurHistoryIdx] значение MakeArrayView(&CountersPerSecHistoryAlloc[BaseIdx], NewNumCounters)
496 Обновляет NumCounters операцией += с Count
498 Возвращает OldNumCounters
```

<a id="sym-1486742"></a>

## UE::Net::FEscalationManager::CheckQuotas

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 502 · function

```
void UE::Net::FEscalationManager::CheckQuotas()
```

AST · строки 502–509

```
504 Если (State.IsValid() && State->HasHitAnyQuota({RegisteredCounters, CountersPerPeriodHistory, MakeArrayView(SecondCounters), MakeArrayView(FrameCounters), EQuotaType::EscalateQuota}))
507   Вызывает UpdateSeverity(ESeverityUpdate::Escalate, EEscalateReason::QuotaLimit)
```

<a id="sym-1486743"></a>

## UE::Net::FEscalationManager::IsDormant

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 511 · function

```
bool UE::Net::FEscalationManager::IsDormant() const
```

AST · строки 511–514

```
513 Возвращает State.IsValid() && State->IsDormant()
```

<a id="sym-1486744"></a>

## UE::Net::FEscalationManager::GetBaseConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 516 · function

```
const UEscalationManagerConfig * UE::Net::FEscalationManager::GetBaseConfig() const
```

AST · строки 516–519

```
518 Возвращает BaseConfig
```

<a id="sym-1486745"></a>

## UE::Net::FEscalationManager::SetManagerContext

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 521 · function

```
void UE::Net::FEscalationManager::SetManagerContext(FString InManagerContext)
```

Выполняет присваивание ManagerContext из InManagerContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 521–524

```
523 Записывает в ManagerContext значение InManagerContext
```

<a id="sym-1486746"></a>

## UE::Net::FEscalationManager::SetNotifySeverityUpdate

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 526 · function

```
void UE::Net::FEscalationManager::SetNotifySeverityUpdate(FNotifySeverityUpdate && InNotifySeverityUpdate)
```

AST · строки 526–529

```
528 Записывает в NotifySeverityUpdate значение MoveTemp(InNotifySeverityUpdate)
```

<a id="sym-1486747"></a>

## UEscalationManagerConfig::LoadStateConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/EscalationStates.cpp, строка 539 · function

```
void UEscalationManagerConfig::LoadStateConfig()
```

Передаёт управление RegisterStateConfig с аргументами EscalationSeverity, EscalationSeverityState. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает RegisterStateConfig(EscalationSeverity, EscalationSeverityState)
```

<a id="sym-1486748"></a>

## LexToString

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetCloseResult.cpp, строка 20 · function

```
const TCHAR * LexToString(ENetCloseResult Enum)
```

AST с фрагментами · строки 20–37

```
22 Объявляет — const TCHAR* ReturnVal = TEXT("::Invalid");
24 Выбор ветви — switch (Enum)
26   Вызывает FOREACH_ENUM_ENETCLOSERESULT(CASE_ENUM_TO_TEXT_RET)
29 Цикл с условием — while (*ReturnVal != ':')
31   Операция — ReturnVal++
34 Обновляет ReturnVal операцией += с 2
36 Возвращает ReturnVal
```

<a id="sym-1486749"></a>

## FromNetworkFailure

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetCloseResult.cpp, строка 39 · function

```
ENetCloseResult FromNetworkFailure(ENetworkFailure::Type Val)
```

AST · строки 39–50

```
41 Объявляет — const UEnum* NetFailEnum = StaticEnum<ENetworkFailure::Type>();
42 Объявляет — const uint32 RawVal = (uint32)Val;
44 Если (NetFailEnum != nullptr && RawVal < (uint32)NetFailEnum->GetMaxEnumValue())
46   Возвращает (ENetCloseResult)RawVal
49 Возвращает ENetCloseResult::Unknown
```

<a id="sym-1486750"></a>

## ToNetworkFailure

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetCloseResult.cpp, строка 52 · function

```
ENetworkFailure::Type ToNetworkFailure(ENetCloseResult Val)
```

AST · строки 52–63

```
54 Объявляет — const UEnum* NetFailEnum = StaticEnum<ENetworkFailure::Type>();
55 Объявляет — const uint32 RawVal = (uint32)Val;
57 Если (NetFailEnum != nullptr && RawVal < (uint32)NetFailEnum->GetMaxEnumValue())
59   Возвращает (ENetworkFailure::Type)RawVal
62 Возвращает ENetworkFailure::Type::ConnectionLost
```

<a id="sym-1486751"></a>

## FromSecurityEvent

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetCloseResult.cpp, строка 65 · function

```
ENetCloseResult FromSecurityEvent(ESecurityEvent::Type Val)
```

AST · строки 65–79

```
67 Если (const UEnum* NetFailEnum = StaticEnum<ENetworkFailure::Type>())
69   Объявляет — const uint32 FirstSecurityEvent = (uint32)NetFailEnum->GetMaxEnumValue();
70   Объявляет — const uint32 ConvertedVal = FirstSecurityEvent + (uint32)Val;
72   Если (ConvertedVal < (uint32)ENetCloseResult::Unknown)
74     Возвращает (ENetCloseResult)(ConvertedVal)
78 Возвращает ENetCloseResult::Unknown
```

<a id="sym-1486752"></a>

## FNetCloseResultEnumTest::RunTest

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetCloseResult.cpp, строка 89 · function

```
bool FNetCloseResultEnumTest::RunTest(const FString & Parameters)
```

AST · строки 89–178

```
91 Объявляет — using namespace UE::Net;
94 Объявляет — const UEnum* NetFailEnum = StaticEnum<ENetworkFailure::Type>();
95 Объявляет — const UEnum* NetCloseResultEnum = StaticEnum<ENetCloseResult>();
96 Объявляет — int64 NetFailEnumLast = 0;
99 Если (TestTrue(TEXT("ENetworkFailure must exist"), NetFailEnum != nullptr) && NetFailEnum != nullptr)
102   Объявляет — const ENetworkFailure::Type LastNetworkFailureEntry = ENetworkFailure::NetChecksumMismatch;
103   Объявляет — const ENetCloseResult LastNetworkFailureDuplicate = ENetCloseResult::NetChecksumMismatch;
105   Записывает в NetFailEnumLast значение NetFailEnum->GetMaxEnumValue() - 1
107   Вызывает TestTrue(TEXT("ENetCloseResult must contain (start with) all ENetworkFailure elements"), (NetFailEnumLast == (int64)LastNetworkFailureEntry) && ((int64)LastNetworkFailureEntry == (int64)LastNetworkFailureDuplicate))
112   Если (NetCloseResultEnum != nullptr)
114     Объявляет — bool bConversionMismatch = false;
116     Цикл — for (int64 EnumIdx=0; EnumIdx<=NetFailEnumLast && !bConversionMismatch; EnumIdx++)
118       Записывает в bConversionMismatch значение NetCloseResultEnum->GetNameStringByValue((int64)FromNetworkFailure((ENetworkFailure::Type)EnumIdx)) != NetFailEnum->GetNameStringByValue(EnumIdx)
122     Вызывает TestFalse(TEXT("Start of ENetCloseResult entries must match ENetworkFailure entries"), bConversionMismatch)
127 Если (NetFailEnum != nullptr)
129   Объявляет — const int64 LastSecurityEvent = (int64)ESecurityEvent::Closed;
131   Вызывает TestTrue(TEXT("Tests must cover all ESecurityEvent entries"), FCString::Strlen(ESecurityEvent::ToString((ESecurityEvent::Type)(LastSecurityEvent + 1))) == 0)
134   Если (NetCloseResultEnum != nullptr)
136     Объявляет — const int64 FirstSecurityEventDuplicate = NetFailEnumLast + 1;
137     Объявляет — bool bFirstMismatch = false;
138     Объявляет — bool bListMismatch = false;
140     Объявляет — auto ConvertSecurityEnumName = [](ESecurityEvent::Type InVal) -> FString { TStringBuilder<256> ConvertedElement; ConvertedElement.Append(TEXT("Security")); ConvertedElement.Append(ToCStr(FString(ESecurityEvent::ToString((ESecurityEvent::Type)InVal)).Replace(TEXT("_"), TEXT("")))); return ConvertedElement.ToString(); };
151     Цикл — for (int64 EnumIdx=0; EnumIdx<=LastSecurityEvent; EnumIdx++)
153       Записывает в bListMismatch значение bListMismatch || NetCloseResultEnum->GetNameStringByValue(FirstSecurityEventDuplicate + EnumIdx) != ConvertSecurityEnumName((ESecurityEvent::Type)EnumIdx)
156       Если (EnumIdx == 0)
158         Записывает в bFirstMismatch значение bListMismatch
162     Вызывает TestFalse(TEXT("ENetCloseResult must contain ESecurityEvent entries, after ENetworkFailure entries"), bFirstMismatch)
163     Вызывает TestFalse(TEXT("ENetCloseResult must contain all ESecurityEvent entries"), bListMismatch)
165     Объявляет — bool bConversionMismatch = false;
167     Цикл — for (int64 EnumIdx=0; EnumIdx<=LastSecurityEvent && !bConversionMismatch; EnumIdx++)
169       Записывает в bConversionMismatch значение NetCloseResultEnum->GetNameStringByValue((int64)FromSecurityEvent((ESecurityEvent::Type)EnumIdx)) != ConvertSecurityEnumName((ESecurityEvent::Type)EnumIdx)
173     Вызывает TestFalse(TEXT("Start of ENetCloseResult entries must match ESecurityEvent entries"), bConversionMismatch)
177 Возвращает true
```

<a id="sym-1486753"></a>

## FNetCloseResultEnumTest::RunTest::__anona4aac54a0102

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetCloseResult.cpp, строка 142 · function

```
FString FNetCloseResultEnumTest::RunTest::__anona4aac54a0102(ESecurityEvent::Type InVal)
```

Лямбда AST · строки 142–149

```
141 Захват лямбды — []
143 Объявляет — TStringBuilder<256> ConvertedElement;
145 Вызывает ConvertedElement.Append(TEXT("Security"))
146 Вызывает ConvertedElement.Append(ToCStr(FString(ESecurityEvent::ToString((ESecurityEvent::Type)InVal)).Replace(TEXT("_"), TEXT(""))))
148 Возвращает ConvertedElement.ToString()
```

<a id="sym-1486754"></a>

## FNetFaultState::GetConfigSection

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 26 · function

```
const TCHAR * FNetFaultState::GetConfigSection()
```

Возвращает результат TEXT с аргументами "NetFault". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TEXT("NetFault")
```

<a id="sym-1486755"></a>

## FNetFaultState::GetBaseConfigClass

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 31 · function

```
UClass * FNetFaultState::GetBaseConfigClass()
```

AST · строки 31–34

```
33 Возвращает FindObject<UClass>(nullptr, TEXT("/Script/Engine.NetFaultConfig"))
```

<a id="sym-1486756"></a>

## FNetFaultState::InitConfigDefaultsInternal

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 37 · function

```
EInitStateDefaultsResult FNetFaultState::InitConfigDefaultsInternal()
```

AST · строки 37–89

```
39 Объявляет — EInitStateDefaultsResult ReturnVal = EInitStateDefaultsResult::Initialized;
41 Объявляет — FString SeverityCategory = GetStateName();
43 Если (SeverityCategory == TEXT("Normal"))
45   Записывает в bDormant значение true
46   Записывает в EscalateQuotaFaultsPerPeriod значение 1
47   Записывает в EscalateQuotaTimePeriod значение 1
49 Иначе
49   Если (SeverityCategory == TEXT("Fault"))
51     Записывает в EscalateQuotaFaultsPerPeriod значение 8
52     Записывает в DescalateQuotaFaultsPerPeriod значение 6
53     Записывает в EscalateQuotaTimePeriod значение 8
54     Записывает в CooloffTime значение 10
55     Записывает в AutoEscalateTime значение 11
57   Иначе
57     Если (SeverityCategory == TEXT("PersistentFault"))
59       Записывает в EscalateQuotaFaultsPerPeriod значение 64
60       Записывает в EscalateQuotaFaultPercentPerPeriod значение 50
61       Записывает в DescalateQuotaFaultsPerPeriod значение 48
62       Записывает в DescalateQuotaFaultPercentPerPeriod значение 40
63       Записывает в EscalateQuotaTimePeriod значение 8
64       Записывает в CooloffTime значение 10
65       Записывает в AutoEscalateTime значение 20
66       Записывает в bLogEscalate значение true
68     Иначе
68       Если (SeverityCategory == TEXT("DisconnectCountdown"))
70         Записывает в EscalateQuotaFaultPercentPerPeriod значение 70
71         Записывает в DescalateQuotaFaultPercentPerPeriod значение 56
72         Записывает в EscalateQuotaTimePeriod значение 16
73         Записывает в CooloffTime значение 10
74         Записывает в AutoEscalateTime значение 60
75         Записывает в bLogEscalate значение true
77       Иначе
77         Если (SeverityCategory == TEXT("Disconnect"))
79           Записывает в bCloseConnection значение true
80           Записывает в bLogEscalate значение true
81           Записывает в EscalateQuotaTimePeriod значение 0
83         Иначе
85           Записывает в ReturnVal значение EInitStateDefaultsResult::NotInitialized
88 Возвращает ReturnVal
```

<a id="sym-1486757"></a>

## FNetFaultState::ApplyImpliedValuesInternal

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 91 · function

```
void FNetFaultState::ApplyImpliedValuesInternal()
```

AST · строки 91–120

```
93 Вызывает Super::ApplyImpliedValuesInternal()
97 Если ((EscalateQuotaFaultsPerPeriod > 0) != (DescalateQuotaFaultsPerPeriod > 0))
99   Объявляет — const int16 QuotaFaultsPerPeriod = FMath::Max(EscalateQuotaFaultsPerPeriod, DescalateQuotaFaultsPerPeriod);
101   Записывает в EscalateQuotaFaultsPerPeriod значение QuotaFaultsPerPeriod
102   Записывает в DescalateQuotaFaultsPerPeriod значение QuotaFaultsPerPeriod
105 Если ((EscalateQuotaFaultPercentPerPeriod > 0) != (DescalateQuotaFaultPercentPerPeriod > 0))
107   Объявляет — const int8 QuotaFaultPercentPerPeriod = FMath::Max(EscalateQuotaFaultPercentPerPeriod, DescalateQuotaFaultPercentPerPeriod);
109   Записывает в EscalateQuotaFaultPercentPerPeriod значение QuotaFaultPercentPerPeriod
110   Записывает в DescalateQuotaFaultPercentPerPeriod значение QuotaFaultPercentPerPeriod
114 Если (EscalateQuotaTimePeriod > 0)
116   Вызывает AllTimePeriods.AddUnique(EscalateQuotaTimePeriod)
119 Записывает в HighestTimePeriod значение FMath::Max(AllTimePeriods)
```

<a id="sym-1486758"></a>

## FNetFaultState::ValidateConfigInternal

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 122 · function

```
void FNetFaultState::ValidateConfigInternal()
```

AST · строки 122–130

```
124 Операция — using EValidateTime = FEscalationState::EValidateTime;
126 Вызывает Super::ValidateConfigInternal()
128 Вызывает ValidateTimePeriod(EscalateQuotaTimePeriod, TEXT("EscalateQuotaTimePeriod"), ((EscalateQuotaFaultsPerPeriod > 0 || EscalateQuotaFaultPercentPerPeriod > 0) ? EValidateTime::MustBeSet : EValidateTime::Optional))
```

<a id="sym-1486759"></a>

## FNetFaultState::HasHitAnyQuota

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 133 · function

```
bool FNetFaultState::HasHitAnyQuota(FHasHitAnyQuotaParms Parms) const
```

AST · строки 133–192

```
135 Объявляет — using namespace UE::Net;
137 Объявляет — bool bReturnVal = false;
138 Объявляет — const uint8 NetworkCorruptionCategory = ToInt(ENetFaultCounterCategory::NetworkCorruption);
140 Если (Parms.RegisteredCounters.Num() > NetworkCorruptionCategory)
142   Объявляет — const TArrayView<int32>& NetCorruptionCounters = Parms.RegisteredCounters[NetworkCorruptionCategory];
144   Если (NetCorruptionCounters.Num() > 0 && (EscalateQuotaFaultsPerPeriod > 0 || EscalateQuotaFaultPercentPerPeriod > 0))
146     Объявляет — const TArrayView<FEscalationCounter>& SecondCounters = Parms.SecondCounters;
147     Объявляет — const TArrayView<FEscalationCounter>& FrameCounters = Parms.FrameCounters;
148     Объявляет — const TArrayView<FEscalationCounter>& CurHistory = Parms.PerPeriodHistory[EscalateQuotaTimePeriod - 1];
149     Объявляет — int32 HighestFaultCount = 0;
150     Объявляет — const uint8 PacketCountIdx = ToInt(ENetFaultCounters::PacketCount);
151     Объявляет — const int32 FullPacketCount = CurHistory[PacketCountIdx].Counter + SecondCounters[PacketCountIdx].Counter + FrameCounters[PacketCountIdx].Counter;
154     Перебор — for (const int32 CounterIdx : NetCorruptionCounters)
156       Объявляет — const int32 FullFaultCount = CurHistory[CounterIdx].Counter + SecondCounters[CounterIdx].Counter + FrameCounters[CounterIdx].Counter;
158       Записывает в HighestFaultCount значение FMath::Max(FullFaultCount, HighestFaultCount)
161     Объявляет — const bool bEscalateQuota = Parms.QuotaType == EQuotaType::EscalateQuota;
162     Объявляет — const int16 QuotaFaultsPerPeriod = (bEscalateQuota ? EscalateQuotaFaultsPerPeriod : DescalateQuotaFaultsPerPeriod);
163     Объявляет — const int16 QuotaFaultPercentPerPeriod = (bEscalateQuota ? EscalateQuotaFaultPercentPerPeriod : DescalateQuotaFaultPercentPerPeriod);
165     Если (QuotaFaultsPerPeriod > 0)
167       Записывает в bReturnVal значение HighestFaultCount >= QuotaFaultsPerPeriod
170     Если (QuotaFaultPercentPerPeriod > 0)
172       Объявляет — const double HighestFaultPercentage = (FullPacketCount > 0 ? (double)HighestFaultCount / (double)FullPacketCount : 0.0) * 100.0;
174       Записывает в bReturnVal значение bReturnVal || (HighestFaultPercentage > QuotaFaultPercentPerPeriod)
177     Ветка препроцессора — #if !UE_BUILD_SHIPPING
178       Если (GNetFaultRecoveryLogQuotaChecks)
180         Объявляет — const double HighestFaultPercentage = (FullPacketCount > 0 ? (double)HighestFaultCount / (double)FullPacketCount : 0.0) * 100.0;
182         Вызывает UE_LOGF(LogNetCore, Log, "FNetFaultState::HasHitAnyQuota: bReturnVal: %i, bEscalateQuota: %i, FullPacketCount: %i, " "HighestFaultCount: %i, QuotaFaultsPerPeriod: %i, QuotaFaultPercentPerPeriod: %i, HighestFaultPercentage: %f", (int32)bReturnVal, (int32)bEscalateQuota, FullPacketCount, HighestFaultCount, QuotaFaultsPerPeriod, QuotaFaultPercentPerPeriod, HighestFaultPercentage)
191 Возвращает bReturnVal
```

<a id="sym-1486760"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::HandleNetResult

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 200 · function

```
EHandleNetResult UE::Net::FNetConnectionFaultRecoveryBase::HandleNetResult(FNetCloseResult && InResult)
```

AST · строки 200–203

```
202 Возвращает FaultManager.HandleNetResult(static_cast<FNetResult&&>(MoveTemp(InResult)))
```

<a id="sym-1486761"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::NotifyHandledFault

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 205 · function

```
EHandleNetResult UE::Net::FNetConnectionFaultRecoveryBase::NotifyHandledFault(FNetResult && InResult)
```

AST · строки 205–234

```
207 Объявляет — EHandleNetResult ReturnVal = EHandleNetResult::Handled;
209 Если (NetFaultEscalationManager.IsValid() && NetFaultEscalationManager->IsDormant())
211   Вызывает TrackedFaults.Reset()
212   Вызывает TrackedFaultEnumHashes.Empty()
215 Объявляет — const uint32 ResultHash = GetTypeHash(InResult);
217 Если (!TrackedFaultEnumHashes.Contains(ResultHash))
219   Вызывает AddToChainResultPtr(TrackedFaults, MoveTemp(InResult))
220   Вызывает TrackedFaultEnumHashes.Add(ResultHash)
223 Если (NetFaultEscalationManager.IsValid())
225   Вызывает NetFaultEscalationManager->CheckQuotas()
227   Если (bDisconnected)
229     Записывает в ReturnVal значение EHandleNetResult::Closed
233 Возвращает ReturnVal
```

<a id="sym-1486762"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::AddNewCounter

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 236 · function

```
int32 UE::Net::FNetConnectionFaultRecoveryBase::AddNewCounter(int32 Count)
```

AST · строки 236–252

```
238 Объявляет — int32 ReturnVal = INDEX_NONE;
240 Если (NetFaultEscalationManager.IsValid())
242   Записывает в ReturnVal значение NetFaultEscalationManager->AddNewCounter(Count)
244 Иначе
246   Записывает в ReturnVal значение LastCounterIndex
248   Обновляет LastCounterIndex операцией += с Count
251 Возвращает ReturnVal
```

<a id="sym-1486763"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::GetFrameCounter

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 254 · function

```
FEscalationCounter & UE::Net::FNetConnectionFaultRecoveryBase::GetFrameCounter(int32 CounterIndex)
```

Границы Ctags · строки 254–262

```
256 Если (!NetFaultEscalationManager.IsValid())
258   Вызывает InitEscalationManager()
261 Возвращает NetFaultEscalationManager->GetFrameCounter(CounterIndex)
```

<a id="sym-1486764"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::RegisterCounterCategory

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetConnectionFaultRecoveryBase.cpp, строка 264 · function

```
void UE::Net::FNetConnectionFaultRecoveryBase::RegisterCounterCategory(ENetFaultCounterCategory Category,int32 CounterIndex)
```

AST · строки 264–276

```
266 Объявляет — const uint8 CastedCategory = ToInt(Category);
268 Если (NetFaultEscalationManager.IsValid())
270   Вызывает NetFaultEscalationManager->RegisterCounterCategory(CastedCategory, CounterIndex)
272 Иначе
274   Вызывает PendingCategories.AddUnique({CastedCategory, CounterIndex})
```

<a id="sym-1486765"></a>

## UE::Net::FNetResult::DynamicToString

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetResult.cpp, строка 17 · function

```
FString UE::Net::FNetResult::DynamicToString(ENetResultString ConversionType) const
```

AST · строки 17–52

```
19 Объявляет — using namespace UE::Net::Private;
21 Объявляет — FString ReturnVal;
22 Объявляет — const bool bIncludeChain = ConversionType == ENetResultString::WithChain;
23 Объявляет — const UEnum* EnumObj = ResultEnumObj.Get();
25 Если (EnumObj != nullptr)
27   Цикл — for (FConstIterator It(*this); It; ++It)
29     Объявляет — FString ResultLex = EnumObj->GetNameStringByValue(It->Result);
31     Если (ConversionType == ENetResultString::ResultEnumOnly)
33       Записывает в ReturnVal значение ResultLex
35     Иначе
37       Вызывает NetResultToString(ReturnVal, *ResultLex, It->ErrorContext, ConversionType)
40     Если (!bIncludeChain)
42       Выходит из ближайшего цикла или switch — break;
46 Иначе
48   Записывает в ReturnVal значение TEXT("BadEnum")
51 Возвращает ReturnVal
```

<a id="sym-1486766"></a>

## UE::Net::Private::NetResultToString

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetResult.cpp, строка 57 · function

```
void UE::Net::Private::NetResultToString(FString & OutResultStr,const TCHAR * LexResult,const FString & ErrorContext,ENetResultString ConversionType)
```

AST · строки 57–84

```
59 Объявляет — TStringBuilder<2048> CurResultStr;
60 Объявляет — const bool bIncludeChain = ConversionType == ENetResultString::WithChain;
62 Если (bIncludeChain)
64   Если (!OutResultStr.IsEmpty())
66     Вызывает CurResultStr.Append(TEXT(", "))
69   Вызывает CurResultStr.AppendChar(TEXT('('))
72 Вызывает CurResultStr.Append(TEXT("Result="))
73 Вызывает CurResultStr.Append(LexResult)
74 Вызывает CurResultStr.Append(TEXT(", ErrorContext=\""))
75 Вызывает CurResultStr.Append(ToCStr(ErrorContext))
76 Вызывает CurResultStr.AppendChar(TEXT('\"'))
78 Если (bIncludeChain)
80   Вызывает CurResultStr.AppendChar(TEXT(')'))
83 Обновляет OutResultStr операцией += с CurResultStr.ToString()
```

<a id="sym-1486767"></a>

## UE::Net::FNetResultManager::AddResultHandler

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetResultManager.cpp, строка 16 · function

```
void UE::Net::FNetResultManager::AddResultHandler(TUniquePtr<FNetResultHandler> && InResultHandler,EAddResultHandlerPos Position)
```

AST · строки 16–26

```
19 Объявляет — TUniquePtr<FNetResultHandler>& NewHandler = OwnedResultHandlers.Add_GetRef(MoveTemp(InResultHandler));
20 Объявляет — const int32 InsertPos = (Position == EAddResultHandlerPos::First ? 0 : ResultHandlers.Num());
22 Вызывает ResultHandlers.Insert(NewHandler.Get(), InsertPos)
24 Записывает в NewHandler->ResultManager значение this
25 Вызывает NewHandler->Init()
```

<a id="sym-1486768"></a>

## UE::Net::FNetResultManager::AddResultHandlerPtr

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetResultManager.cpp, строка 28 · function

```
void UE::Net::FNetResultManager::AddResultHandlerPtr(FNetResultHandler * InResultHandler,EAddResultHandlerPos Position)
```

AST · строки 28–36

```
30 Объявляет — const int32 InsertPos = (Position == EAddResultHandlerPos::First ? 0 : ResultHandlers.Num());
32 Вызывает ResultHandlers.Insert(InResultHandler, InsertPos)
34 Записывает в InResultHandler->ResultManager значение this
35 Вызывает InResultHandler->Init()
```

<a id="sym-1486769"></a>

## UE::Net::FNetResultManager::HandleNetResult

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetResultManager.cpp, строка 38 · function

```
EHandleNetResult UE::Net::FNetResultManager::HandleNetResult(FNetResult && InResult)
```

AST · строки 38–56

```
40 Перебор — for (FNetResultHandler* CurHandler : ResultHandlers)
42   Объявляет — EHandleNetResult CurResult = CurHandler->HandleNetResult(MoveTemp(InResult));
44   Если (CurResult != EHandleNetResult::NotHandled)
46     Возвращает CurResult
50 Если (UnhandledResultCallback)
52   Возвращает UnhandledResultCallback(MoveTemp(InResult))
55 Возвращает EHandleNetResult::NotHandled
```

<a id="sym-1486770"></a>

## UE::Net::FNetResultManager::SetUnhandledResultCallback

Source/Runtime/Net/Core/Private/Net/Core/Connection/NetResultManager.cpp, строка 58 · function

```
void UE::Net::FNetResultManager::SetUnhandledResultCallback(FUnhandledResultFunc InCallback)
```

AST · строки 58–61

```
60 Записывает в UnhandledResultCallback значение MoveTemp(InCallback)
```

<a id="sym-1486771"></a>

## LexToString

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 106 · function

```
const TCHAR * LexToString(ERPCDoSEscalateReason Reason)
```

AST · строки 106–125

```
108 Выбор ветви — switch (Reason)
110   Ветка ERPCDoSEscalateReason::CountLimit
111     Возвращает TEXT("CountLimit")
113   Ветка ERPCDoSEscalateReason::TimeLimit
114     Возвращает TEXT("TimeLimit")
116   Ветка ERPCDoSEscalateReason::AutoEscalate
117     Возвращает TEXT("AutoEscalate")
119   Ветка ERPCDoSEscalateReason::Deescalate
120     Возвращает TEXT("Deescalate")
122   Ветка default
123     Возвращает TEXT("Unknown")
```

<a id="sym-1486772"></a>

## FRPCDoSState::ApplyImpliedValues

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 132 · function

```
void FRPCDoSState::ApplyImpliedValues()
```

AST · строки 132–142

```
134 Записывает в EscalateQuotaTimePeriod значение (EscalateQuotaRPCsPerPeriod != -1 || EscalateTimeQuotaMSPerPeriod != -1) ? EscalateQuotaTimePeriod : -1
135 Записывает в RPCRepeatLimitTimePeriod значение (RPCRepeatLimitPerPeriod != -1 || RPCRepeatLimitMSPerPeriod != -1) ? RPCRepeatLimitTimePeriod : -1
137 Записывает в bTrackRecentRPCs значение bTrackRecentRPCs || (RPCRepeatLimitPerPeriod != -1 && RPCRepeatLimitTimePeriod != -1)
138 Записывает в EscalateTimeQuotaSecsPerFrame значение (EscalateTimeQuotaMSPerFrame != -1 ? (EscalateTimeQuotaMSPerFrame / 1000.0) : 0.0)
139 Записывает в EscalateTimeQuotaSecsPerPeriod значение (EscalateTimeQuotaMSPerPeriod != -1 ? (EscalateTimeQuotaMSPerPeriod / 1000.0) : 0.0)
140 Записывает в RPCRepeatLimitSecsPerPeriod значение (RPCRepeatLimitMSPerPeriod != -1 ? (RPCRepeatLimitMSPerPeriod / 1000.0) : 0.0)
141 Записывает в EscalationTimeToleranceSeconds значение (EscalationTimeToleranceMS != -1 ? (EscalationTimeToleranceMS / 1000.0) : 0.0)
```

<a id="sym-1486773"></a>

## FRPCDoSState::HasHitQuota_Count

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 144 · function

```
bool FRPCDoSState::HasHitQuota_Count(const FRPCDoSCounters (& PerPeriodHistory)[16],FRPCDoSCounters & InFrameCounter) const
```

AST · строки 144–166

```
146 Объявляет — bool bReturnVal = EscalateQuotaRPCsPerFrame > 0 && InFrameCounter.RPCCounter >= EscalateQuotaRPCsPerFrame;
148 Ветка препроцессора — #if RPC_QUOTA_DEBUG
149   Вызывает UE_CLOGF(bReturnVal, LogNetCore, Log, "HasHitQuota_Count: Hit Frame Quota: RPCCounter: %i, Limit: %i", InFrameCounter.RPCCounter, EscalateQuotaRPCsPerFrame)
153 Если (EscalateQuotaRPCsPerPeriod > 0 && !bReturnVal)
155   Объявляет — const FRPCDoSCounters& PeriodCounter = PerPeriodHistory[EscalateQuotaTimePeriod - 1];
157   Записывает в bReturnVal значение PeriodCounter.RPCCounter + InFrameCounter.RPCCounter >= EscalateQuotaRPCsPerPeriod
159   Ветка препроцессора — #if RPC_QUOTA_DEBUG
160     Вызывает UE_CLOGF(bReturnVal, LogNetCore, Log, "HasHitQuota_Count: Hit Period Quota: RPCsPerPeriodCounter: %i, Limit: %i", (PeriodCounter.RPCCounter + InFrameCounter.RPCCounter), EscalateQuotaRPCsPerPeriod)
165 Возвращает bReturnVal
```

<a id="sym-1486774"></a>

## FRPCDoSState::HasHitQuota_Time

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 168 · function

```
bool FRPCDoSState::HasHitQuota_Time(const FRPCDoSCounters (& PerPeriodHistory)[16],FRPCDoSCounters & InFrameCounter) const
```

AST · строки 168–211

```
170 Объявляет — bool bReturnVal = EscalateTimeQuotaMSPerFrame > 0 && InFrameCounter.AccumRPCTime >= EscalateTimeQuotaSecsPerFrame;
172 Ветка препроцессора — #if RPC_QUOTA_DEBUG
173   Объявляет — bool bDebugReturnVal = EscalateTimeQuotaMSPerFrame > 0 && InFrameCounter.DebugAccumRPCTime >= EscalateTimeQuotaSecsPerFrame;
175   Вызывает UE_CLOGF(bReturnVal, LogNetCore, Log, "HasHitQuota_Time: Hit Frame Quota: AccumRPCTime: %f, DebugAccumRPCTime: %f, Limit: %f (%i ms)", InFrameCounter.AccumRPCTime, InFrameCounter.DebugAccumRPCTime, EscalateTimeQuotaSecsPerFrame, EscalateTimeQuotaMSPerFrame)
180   Вызывает UE_CLOGF(bReturnVal ^ bDebugReturnVal, LogNet, Warning, "HasHitQuota_Time: Approximate vs Debug Quota mismatch: AccumRPCTime: %f, DebugAccumRPCTime: %f, Limit: %f (%i ms)", InFrameCounter.AccumRPCTime, InFrameCounter.DebugAccumRPCTime, EscalateTimeQuotaSecsPerFrame, EscalateTimeQuotaMSPerFrame)
186 Если (EscalateTimeQuotaMSPerPeriod > 0 && !bReturnVal)
188   Объявляет — const FRPCDoSCounters& PeriodCounter = PerPeriodHistory[EscalateQuotaTimePeriod - 1];
190   Записывает в bReturnVal значение (PeriodCounter.AccumRPCTime + InFrameCounter.AccumRPCTime) >= EscalateTimeQuotaSecsPerPeriod
192   Ветка препроцессора — #if RPC_QUOTA_DEBUG
193     Записывает в bDebugReturnVal значение (PeriodCounter.DebugAccumRPCTime + InFrameCounter.DebugAccumRPCTime) >= EscalateTimeQuotaSecsPerPeriod
196     Вызывает UE_CLOGF(bReturnVal, LogNetCore, Log, "HasHitQuota_Time: Hit Period Quota: AccumPerPeriodRPCTime: %f, DebugAccumPerPeriodRPCTime: %f, Limit: %f (%i ms)", (PeriodCounter.AccumRPCTime + InFrameCounter.AccumRPCTime), (PeriodCounter.DebugAccumRPCTime + InFrameCounter.DebugAccumRPCTime), EscalateTimeQuotaSecsPerPeriod, EscalateTimeQuotaMSPerPeriod)
202     Вызывает UE_CLOGF(bReturnVal ^ bDebugReturnVal, LogNetCore, Warning, "HasHitQuota_Time: Approximate vs Debug Period Quota mismatch: " "AccumPerPeriodRPCTime: %f, DebugAccumPerPeriodRPCTime: %f, Limit: %f (%i ms)", (PeriodCounter.AccumRPCTime + InFrameCounter.AccumRPCTime), (PeriodCounter.DebugAccumRPCTime + InFrameCounter.DebugAccumRPCTime), EscalateTimeQuotaSecsPerPeriod, EscalateTimeQuotaMSPerPeriod)
210 Возвращает bReturnVal
```

<a id="sym-1486775"></a>

## FRPCDoSStateConfig::ApplyImpliedValues

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 218 · function

```
void FRPCDoSStateConfig::ApplyImpliedValues()
```

AST · строки 218–233

```
220 Вызывает FRPCDoSState::ApplyImpliedValues()
222 Если (EscalateQuotaTimePeriod > 0)
224   Вызывает AllTimePeriods.AddUnique(EscalateQuotaTimePeriod)
227 Если (RPCRepeatLimitTimePeriod > 0)
229   Вызывает AllTimePeriods.AddUnique(RPCRepeatLimitTimePeriod)
232 Записывает в HighestTimePeriod значение FMath::Max(AllTimePeriods)
```

<a id="sym-1486776"></a>

## FRPCDoSStateConfig::LoadStructConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 235 · function

```
bool FRPCDoSStateConfig::LoadStructConfig(const TCHAR * SectionName,const TCHAR * InFilename)
```

AST · строки 235–277

```
237 Объявляет — bool bSuccess = false;
238 Объявляет — FString ConfigFile = (InFilename != nullptr ? InFilename : GEngineIni);
239 Объявляет — TArray<FString> StructVars;
240 Объявляет — bool bFoundSection = GConfig->GetSection(SectionName, StructVars, ConfigFile);
242 Если (bFoundSection)
244   Записывает в bSuccess значение true
246   Перебор — for (const FString& CurVar : StructVars)
248     Объявляет — FString Var;
249     Объявляет — FString Value;
251     Если (CurVar.Split(TEXT("="), &Var, &Value))
253       Объявляет — FProperty* CurProp = FRPCDoSStateConfig::StaticStruct()->FindPropertyByName(*Var);
255       Если (CurProp != nullptr)
257         Если (CurProp->HasAllPropertyFlags(CPF_Config))
259           Вызывает CurProp->ImportText_InContainer(*Value, this, nullptr, 0)
261         Иначе
263           Вызывает UE_LOGF(LogNetCore, Error, "FRPCDoSStateConfig: Ini property '%ls' is not a config property.", *Var)
266       Иначе
268         Вызывает UE_LOGF(LogNetCore, Error, "FRPCDoSStateConfig: Ini property '%ls' not found.", *Var)
273   Вызывает ApplyImpliedValues()
276 Возвращает bSuccess
```

<a id="sym-1486777"></a>

## FRPCDoSStateConfig::ValidateConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 279 · function

```
void FRPCDoSStateConfig::ValidateConfig()
```

AST · строки 279–304

```
281 Объявляет — auto ValidateTimePeriod = [](int8& Value, const TCHAR* PropertyName, bool bMustBeSet) { int32 BaseValue = bMustBeSet ? 1 : 0; if (Value < BaseValue || Value > 16) { UE_LOGF(LogNetCore, Warning, "FRPCDoSStateConfig: %ls '%i' must be between %i and 16. Clamping.", PropertyName, Value, BaseValue); Value = static_cast<int8>(FMath::Clamp((int32)Value, BaseValue, 16)); } };
294 Вызывает ValidateTimePeriod(EscalateQuotaTimePeriod, TEXT("EscalateQuotaTimePeriod"), (EscalateQuotaRPCsPerPeriod > 0 || EscalateTimeQuotaMSPerPeriod > 0))
297 Вызывает ValidateTimePeriod(RPCRepeatLimitTimePeriod, TEXT("RPCRepeatLimitTimePeriod"), (RPCRepeatLimitPerPeriod > 0 || RPCRepeatLimitMSPerPeriod > 0))
300 Если (AutoEscalateTime > 0 && AutoEscalateTime < CooloffTime)
302   Вызывает UE_LOGF(LogNetCore, Warning, "FRPCDoSStateConfig: AutoEscalateTime must be larger than CooloffTime.")
```

<a id="sym-1486778"></a>

## FRPCDoSStateConfig::ValidateConfig::__anond691e1180102

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 282 · function

```
FRPCDoSStateConfig::ValidateConfig::__anond691e1180102(int8& Value, const TCHAR* PropertyName, bool bMustBeSet)
```

Лямбда AST · строки 282–292

```
281 Захват лямбды — []
283 Объявляет — int32 BaseValue = bMustBeSet ? 1 : 0;
285 Если (Value < BaseValue || Value > 16)
287   Вызывает UE_LOGF(LogNetCore, Warning, "FRPCDoSStateConfig: %ls '%i' must be between %i and 16. Clamping.", PropertyName, Value, BaseValue)
290   Записывает в Value значение static_cast<int8>(FMath::Clamp((int32)Value, BaseValue, 16))
```

<a id="sym-1486779"></a>

## FRPCDoSStateConfig::GetHighestTimePeriod

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 306 · function

```
int8 FRPCDoSStateConfig::GetHighestTimePeriod() const
```

AST · строки 306–309

```
308 Возвращает HighestTimePeriod
```

<a id="sym-1486780"></a>

## FRPCDoSStateConfig::GetAllTimePeriods

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 311 · function

```
const TArray<int8> & FRPCDoSStateConfig::GetAllTimePeriods() const
```

Границы Ctags · строки 311–314

```
313 Возвращает AllTimePeriods
```

<a id="sym-1486781"></a>

## FRPCDoSStateConfig::ApplyState

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 316 · function

```
void FRPCDoSStateConfig::ApplyState(FRPCDoSState & Target)
```

AST · строки 316–334

```
318 Записывает в Target.bLogEscalate значение bLogEscalate
319 Записывает в Target.bSendEscalateAnalytics значение bSendEscalateAnalytics
320 Записывает в Target.bKickPlayer значение bKickPlayer
321 Записывает в Target.bTrackRecentRPCs значение bTrackRecentRPCs
322 Записывает в Target.EscalateQuotaRPCsPerFrame значение EscalateQuotaRPCsPerFrame
323 Записывает в Target.EscalateTimeQuotaMSPerFrame значение EscalateTimeQuotaMSPerFrame
324 Записывает в Target.EscalateQuotaRPCsPerPeriod значение EscalateQuotaRPCsPerPeriod
325 Записывает в Target.EscalateTimeQuotaMSPerPeriod значение EscalateTimeQuotaMSPerPeriod
326 Записывает в Target.EscalateQuotaTimePeriod значение EscalateQuotaTimePeriod
327 Записывает в Target.RPCRepeatLimitPerPeriod значение RPCRepeatLimitPerPeriod
328 Записывает в Target.RPCRepeatLimitMSPerPeriod значение RPCRepeatLimitMSPerPeriod
329 Записывает в Target.RPCRepeatLimitTimePeriod значение RPCRepeatLimitTimePeriod
330 Записывает в Target.CooloffTime значение CooloffTime
331 Записывает в Target.AutoEscalateTime значение AutoEscalateTime
333 Вызывает Target.ApplyImpliedValues()
```

<a id="sym-1486782"></a>

## FRPCDoSDetection::Init

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 341 · function

```
void FRPCDoSDetection::Init(FName NetDriverName,TSharedPtr<FNetAnalyticsAggregator> & AnalyticsAggregator,TSharedPtr<FRPCDoSAnalyticsSender> AnalyticsSender,FGetRPCDoSAddress && InAddressFunc,FGetRPCDoSPlayerUID && InPlayerUIDFunc,FRPCDoSKickPlayer && InKickPlayerFunc)
```

AST · строки 341–372

```
345 Записывает в AddressFunc значение MoveTemp(InAddressFunc)
346 Записывает в PlayerUIDFunc значение MoveTemp(InPlayerUIDFunc)
347 Записывает в KickPlayerFunc значение MoveTemp(InKickPlayerFunc)
349 Вызывает InitConfig(NetDriverName)
351 Если (bRPCDoSDetection && bRPCDoSAnalytics && AnalyticsAggregator.IsValid())
353   Записывает в RPCDoSAnalyticsData значение REGISTER_NET_ANALYTICS(AnalyticsAggregator, FRPCDoSAnalyticsData, TEXT("Core.ServerRPCDoS"))
355   Если (RPCDoSAnalyticsData.IsValid())
357     Вызывает RPCDoSAnalyticsData->SetAnalyticsSender(AnalyticsSender)
361 Объявляет — double CurSeconds = FPlatformTime::Seconds();
363 Вызывает InitState(CurSeconds)
365 Если (bRPCDoSAnalytics)
367   Вызывает FPlatformTime::AutoUpdateGameThreadCPUTime(0.25)
371 Вызывает PreTickDispatch(CurSeconds)
```

<a id="sym-1486783"></a>

## FRPCDoSDetection::InitConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 375 · function

```
void FRPCDoSDetection::InitConfig(FName NetDriverName)
```

AST · строки 375–511

```
377 Объявляет — URPCDoSDetectionConfig* CurConfigObj = URPCDoSDetectionConfig::Get(NetDriverName);
379 Если (CurConfigObj != nullptr)
381   Записывает в bRPCDoSDetection значение CurConfigObj->bRPCDoSDetection
382   Записывает в bRPCDoSAnalytics значение CurConfigObj->bRPCDoSAnalytics
383   Записывает в HitchTimeQuotaMS значение CurConfigObj->HitchTimeQuotaMS
384   Записывает в HitchSuspendDetectionTimeMS значение CurConfigObj->HitchSuspendDetectionTimeMS
386   Если (NextTimeQuotaCheck == 0.0 && CurConfigObj->InitialConnectToleranceMS > 0)
388     Записывает в NextTimeQuotaCheck значение FPlatformTime::Seconds() + (CurConfigObj->InitialConnectToleranceMS / 1000.0)
391   Записывает в RPCBlockAllowList значение CurConfigObj->RPCBlockAllowlist
395 Объявляет — FString RPCDoSDetectionOverride = CVarRPCDoSDetectionOverride.GetValueOnAnyThread();
397 Если (RPCDoSDetectionOverride.Contains(TEXT(",")) || RPCDoSDetectionOverride.Contains(TEXT("=")))
399   Объявляет — TArray<FString> NetDriverOverrides;
401   Вызывает RPCDoSDetectionOverride.ParseIntoArray(NetDriverOverrides, TEXT(","))
403   Перебор — for (const FString& CurOverride : NetDriverOverrides)
405     Объявляет — TArray<FString> KeyVal;
407     Вызывает CurOverride.ParseIntoArray(KeyVal, TEXT("="))
409     Если (KeyVal.Num() > 1 && KeyVal[0] == NetDriverName.ToString() && !KeyVal[1].IsEmpty())
411       Записывает в bRPCDoSDetection значение (FCString::Atoi(*KeyVal[1]) == 0) ? false : true
415 Иначе
415   Если (!RPCDoSDetectionOverride.IsEmpty())
417     Объявляет — const bool bOverrideVal = (FCString::Atoi(*RPCDoSDetectionOverride) == 0) ? false : true;
419     Если (bOverrideVal)
422       Если (NetDriverName == NAME_GameNetDriver)
424         Записывает в bRPCDoSDetection значение bOverrideVal
427     Иначе
429       Записывает в bRPCDoSDetection значение bOverrideVal
434 Вызывает DetectionSeverity.Empty()
436 Если (bRPCDoSDetection)
438   Объявляет — int32 HighestHistoryRequirment = 0;
440   Если (CurConfigObj != nullptr)
442     Объявляет — TArray<FString>& SeverityCategories = CurConfigObj->DetectionSeverity;
443     Объявляет — const TCHAR* RPCDoSSectionName = URPCDoSDetectionConfig::GetConfigSectionName();
445     Перебор — for (const FString& CurCategory : SeverityCategories)
447       Объявляет — FString CurSection = FString(RPCDoSSectionName) + TEXT(".") + CurCategory;
449       Если (GConfig->DoesSectionExist(*CurSection, GEngineIni))
451         Объявляет — FRPCDoSStateConfig& CurState = DetectionSeverity.AddDefaulted_GetRef();
453         Записывает в CurState.SeverityCategory значение CurCategory
455         Объявляет — bool bSuccess = CurState.LoadStructConfig(*CurSection, *GEngineIni);
457         Если (bSuccess)
459           Объявляет — const int8 HighestTimePeriod = CurState.GetHighestTimePeriod();
461           Записывает в HighestHistoryRequirment значение FMath::Max(HighestHistoryRequirment, (int32)(CurState.CooloffTime + HighestTimePeriod))
462           Записывает в MaxRPCTrackingPeriod значение FMath::Max(MaxRPCTrackingPeriod, HighestTimePeriod)
464         Иначе
466           Вызывает UE_LOGF(LogNetCore, Warning, "RPC DoS Detection failed to load ini section: %ls", *CurSection)
469       Иначе
471         Вызывает UE_LOGF(LogNetCore, Warning, "RPC DoS detection could not find ini section: %ls", *CurSection)
476   Если (DetectionSeverity.Num() > 0)
478     Вызывает DetectionSeverity[ActiveState].ApplyState(*this)
480     Вызывает CounterPerSecHistory.SetNum(HighestHistoryRequirment)
482   Иначе
484     Вызывает UE_LOGF(LogNetCore, Warning, "RPC DoS detection enabled, but no DetectionSeverity states specified! Disabling.")
486     Записывает в bRPCDoSDetection значение false
491 Если (bRPCDoSDetection)
493   Если (ActiveRPCTracking.Num() == 0)
495     Вызывает ActiveRPCTracking.Empty(DefaultActiveRPCTrackingSize)
498   Объявляет — FString RPCTrackingStr = CVarRPCDoSForcedRPCTracking.GetValueOnAnyThread();
500   Если (!RPCTrackingStr.IsEmpty())
502     Объявляет — TArray<FString> RPCTrackingParms;
504     Вызывает RPCTrackingStr.ParseIntoArray(RPCTrackingParms, TEXT(","))
506     Записывает в ForcedRPCTracking значение FName(*RPCTrackingParms[0])
507     Записывает в ForcedRPCTrackingChance значение RPCTrackingParms.Num() > 1 ? FCString::Atof(*RPCTrackingParms[1]) : 1.0
508     Записывает в ForcedRPCTrackingLength значение RPCTrackingParms.Num() > 2 ? FCString::Atof(*RPCTrackingParms[2]) : 0.0
```

<a id="sym-1486784"></a>

## FRPCDoSDetection::UpdateSeverity_Private

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 513 · function

```
void FRPCDoSDetection::UpdateSeverity_Private(ERPCDoSSeverityUpdate Update,ERPCDoSEscalateReason Reason)
```

AST с фрагментами · строки 513–760

```
515 Объявляет — bool bEscalate = Update == ERPCDoSSeverityUpdate::Escalate || Update == ERPCDoSSeverityUpdate::AutoEscalate;
516 Объявляет — int32 NewStateIdx = FMath::Clamp(ActiveState + (bEscalate ? 1 : -1), 0, DetectionSeverity.Num()-1);
519 Объявляет — const bool bPreventKick = CVarAllowRPCDoSDetectionKicking.GetValueOnAnyThread() == 0;
521 Если (DetectionSeverity[NewStateIdx].bKickPlayer && bPreventKick)
523   Записывает в NewStateIdx значение ActiveState
526 Если (NewStateIdx != ActiveState)
528   Объявляет — double CurTime = FPlatformTime::Seconds();
531   Вызывает CachePlayerAddress()
532   Вызывает CachePlayerUID()
534   Объявляет — FTickScope& TickScope = GetTickScope();
536   Если (bEscalate)
538     Записывает в LastMetEscalationConditions значение CurTime
540   Иначе
544     Объявляет — bool bCooloffReached = true;
546     Цикл с условием — while (bCooloffReached && NewStateIdx > 0)
548       Объявляет — FRPCDoSStateConfig& PrevState = DetectionSeverity[NewStateIdx-1];
549       Объявляет — FRPCDoSStateConfig& CurState = DetectionSeverity[NewStateIdx];
550       Объявляет — int32 CurStateCooloffTime = CurState.CooloffTime;
551       Объявляет — const TArray<int8>& CurStateTimePeriods = CurState.GetAllTimePeriods();
552       Объявляет — FRPCDoSCounters CurPerPeriodHistory[16] = {};
554       Вызывает check(CounterPerSecHistory.Num() >= CurStateCooloffTime)
557       Цикл — for (int32 SecondsDelta=0; SecondsDelta<CurStateCooloffTime; SecondsDelta++)
559         Объявляет — int32 StartIdx = LastCounterPerSecHistoryIdx - SecondsDelta;
561         Записывает в StartIdx значение (StartIdx < 0 ? CounterPerSecHistory.Num() + StartIdx : StartIdx)
563         Вызывает check(StartIdx >= 0 && StartIdx < CounterPerSecHistory.Num())
565         Вызывает RecalculatePeriodHistory(CurStateTimePeriods, CurPerPeriodHistory, StartIdx)
568         Если (PrevState.HasHitQuota_Count(CurPerPeriodHistory, TickScope.FrameCounter) || PrevState.HasHitQuota_Time(CurPerPeriodHistory, TickScope.FrameCounter))
572           Записывает в LastMetEscalationConditions значение CurTime - (double)SecondsDelta
574           Записывает в bCooloffReached значение false
575           Выходит из ближайшего цикла или switch — break;
579       Если (bCooloffReached)
581         Операция — NewStateIdx--
587   Объявляет — FRPCDoSStateConfig& OldState = DetectionSeverity[ActiveState];
589   Цикл с условием — while (true)
591     Объявляет — FRPCDoSStateConfig& CurState = DetectionSeverity[NewStateIdx];
593     Записывает в ActiveState значение static_cast<int8>(NewStateIdx)
595     Вызывает CurState.ApplyState(*this)
597     Объявляет — const TArray<int8>& NeededTimePeriods = DetectionSeverity[ActiveState].GetAllTimePeriods();
599     Вызывает RecalculatePeriodHistory(NeededTimePeriods, CounterPerPeriodHistory)
603     Если (bEscalate && (HasHitQuota_Count(CounterPerPeriodHistory, TickScope.FrameCounter) || HasHitQuota_Time(CounterPerPeriodHistory, TickScope.FrameCounter)))
606       Записывает в NewStateIdx значение FMath::Clamp(ActiveState + 1, 0, DetectionSeverity.Num()-1)
608       Если (DetectionSeverity[NewStateIdx].bKickPlayer && bPreventKick)
610         Записывает в NewStateIdx значение ActiveState
611         Выходит из ближайшего цикла или switch — break;
614       Если (NewStateIdx == ActiveState)
616         Выходит из ближайшего цикла или switch — break;
619     Иначе
621       Выходит из ближайшего цикла или switch — break;
626   Объявляет — FRPCDoSStateConfig& NewState = DetectionSeverity[NewStateIdx];
628   Если (bLogEscalate)
630     Вызывает UE_LOGF(LogNetCore, Warning, "Updated RPC DoS detection severity for '%ls' from '%ls' to '%ls' (Reason: %ls)", *GetPlayerAddress(), *OldState.SeverityCategory, *NewState.SeverityCategory, LexToString(Reason))
635   Вызывает InitState(CurTime)
638   Если (bEscalate)
640     Операция — NewState.EscalationCount++
642     Если (ActiveState > WorstActiveState)
644       Записывает в WorstActiveState значение ActiveState
646       Записывает в AnalyticsVars.MaxSeverityIndex значение ActiveState
647       Записывает в AnalyticsVars.MaxSeverityCategory значение NewState.SeverityCategory
650     Если (ActiveState > WorstAnalyticsState && !NewState.bEscalationConfirmed)
652       Записывает в NewState.bEscalationConfirmed значение NewState.EscalationCount >= NewState.EscalationCountTolerance || (NewState.EscalationTimeToleranceMS != -1 && TickScope.FrameCounter.AccumRPCTime >= NewState.EscalationTimeToleranceSeconds)
655       Если (NewState.bEscalationConfirmed)
657         Объявляет — TArray<FName> UntimedRPCs;
658         Объявляет — double RPCGroupTime = 0.0;
659         Объявляет — const int8 OldWorstState = WorstAnalyticsState;
661         Записывает в WorstAnalyticsState значение ActiveState
663         Если (bRPCDoSAnalytics && bSendEscalateAnalytics && RPCDoSAnalyticsData.IsValid() && RPCDoSAnalyticsData->WorstAnalyticsState < WorstAnalyticsState)
666           Объявляет — const FString& PlayerIP = GetPlayerAddress();
667           Объявляет — const FString& PlayerUID = GetPlayerUID();
670           Объявляет — int32 WorstCountPerSec = 0;
671           Объявляет — double WorstTimePerSec = 0.0;
673           Цикл — for (int32 SecIdx=0; SecIdx<OldState.EscalateQuotaTimePeriod; SecIdx++)
675             Объявляет — int32 PerSecHistoryIdx = LastCounterPerSecHistoryIdx - SecIdx;
677             Записывает в PerSecHistoryIdx значение (PerSecHistoryIdx < 0 ? CounterPerSecHistory.Num() + PerSecHistoryIdx : PerSecHistoryIdx)
679             Записывает в WorstCountPerSec значение FMath::Max(CounterPerSecHistory[PerSecHistoryIdx].RPCCounter, WorstCountPerSec)
680             Записывает в WorstTimePerSec значение FMath::Max(CounterPerSecHistory[PerSecHistoryIdx].AccumRPCTime, WorstTimePerSec)
687           Если (ShouldMonitorReceivedRPC() && PacketScopePrivate.IsActive())
689             Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
690             Объявляет — FLightweightRPCTracking& LightweightRPCTracking = SequentialRPCScope.LightweightRPCTracking;
692             Если (SequentialRPCScope.LightweightRPCTracking.Count > 0)
694               Цикл — for (int32 LWIdx=0; LWIdx<LightweightRPCTracking.Count; LWIdx++)
696                 Вызывает UntimedRPCs.AddUnique(LightweightRPCTracking.RPC[LWIdx].Name)
699               Вызывает UntimedRPCs.Sort( [](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
705               Записывает в LightweightRPCTracking.Count значение 0
707               Объявляет — FPacketScope& PacketScope = GetPacketScope();
709               Записывает в RPCGroupTime значение FPlatformTime::Seconds() - PacketScope.ReceivedPacketStartTime
714           Вызывает RPCDoSAnalyticsData->FireEvent_ServerRPCDoSEscalation(NewStateIdx, NewState.SeverityCategory, WorstCountPerSec, WorstTimePerSec, PlayerIP, PlayerUID, UntimedRPCs, RPCGroupTime)
718           Записывает в RPCDoSAnalyticsData->WorstAnalyticsState значение WorstAnalyticsState
721         Если (bLogEscalate)
723           Вызывает UE_LOGF(LogNetCore, Warning, "Updated analytics RPC DoS detection severity from '%ls' to '%ls'.", *DetectionSeverity[OldWorstState].SeverityCategory, *NewState.SeverityCategory)
727           Если (UntimedRPCs.Num() > 0)
729             Объявляет — TStringBuilder<2048> RPCGroupStr;
731             Перебор — for (const FName& CurRPC : UntimedRPCs)
733               Если (RPCGroupStr.Len() > 0)
735                 Вызывает RPCGroupStr.Append(TEXT(", "))
738               Вызывает RPCGroupStr.Append(*CurRPC.ToString())
741             Вызывает UE_LOGF(LogNetCore, Log, "RPC DoS escalation Untimed RPC's: Time: %f, RPC's: %ls", RPCGroupTime, ToCStr(RPCGroupStr.ToString()))
746         Записывает в AnalyticsVars.MaxAnalyticsSeverityIndex значение ActiveState
747         Записывает в AnalyticsVars.MaxAnalyticsSeverityCategory значение NewState.SeverityCategory
751     Если (bKickPlayer && KickPlayerFunc)
753       Вызывает UE_LOGF(LogNetCore, Warning, "RPC DoS detection kicking player IP '%ls', UID '%ls'.", *GetPlayerAddress(), *GetPlayerUID())
756       Вызывает KickPlayerFunc()
```

<a id="sym-1486785"></a>

## FRPCDoSDetection::UpdateSeverity_Private::__anond691e1180202

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 701 · function

```
FRPCDoSDetection::UpdateSeverity_Private::__anond691e1180202(const FName& A, const FName& B)
```

Лямбда AST · строки 701–703

```
700 Захват лямбды — []
702 Возвращает A.ToString() < B.ToString()
```

<a id="sym-1486786"></a>

## FRPCDoSDetection::PreTickDispatch

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 762 · function

```
void FRPCDoSDetection::PreTickDispatch(double TimeSeconds)
```

AST · строки 762–875

```
764 Ветка препроцессора — #if RPC_DOS_DEV_STATS
765   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RPCDoS_Checks)
768 Вызывает TickScopePrivate.SetActive(true)
770 Если (bRPCDoSDetection)
772   Записывает в NextTimeQuotaCheck значение FMath::Max(TimeSeconds + TimeQuotaCheckInterval, NextTimeQuotaCheck)
774   Если (HitchTimeQuotaMS > 0 && ReceivedPacketEndTime != 0.0)
777     Если (LastPreTickDispatchTime > ReceivedPacketEndTime)
779       Записывает в ReceivedPacketEndTime значение LastPreTickDispatchTime
782     Объявляет — double EstHitchTimeMS = (TimeSeconds - ReceivedPacketEndTime) * 1000.0;
784     Если ((int32)EstHitchTimeMS >= HitchTimeQuotaMS)
786       Записывает в bHitchSuspendDetection значение true
787       Записывает в HitchSuspendDetectionStartTime значение TimeSeconds
789     Иначе
789       Если (bHitchSuspendDetection && (int32)((TimeSeconds - HitchSuspendDetectionStartTime) * 1000.0) > HitchSuspendDetectionTimeMS)
791         Записывает в bHitchSuspendDetection значение false
795   Если (ActiveState > 0)
797     Объявляет — FTickScope& TickScope = GetTickScope();
798     Объявляет — double ActiveStateTime = TimeSeconds - LastMetEscalationConditions;
800     Если (CooloffTime > 0 && ActiveStateTime > CooloffTime)
802       Вызывает TickScope.UpdateSeverity(*this, ERPCDoSSeverityUpdate::Deescalate, ERPCDoSEscalateReason::Deescalate)
804     Иначе
804       Если (AutoEscalateTime > 0 && ActiveStateTime > AutoEscalateTime)
806         Вызывает TickScope.UpdateSeverity(*this, ERPCDoSSeverityUpdate::AutoEscalate, ERPCDoSEscalateReason::AutoEscalate)
810   Если (ForcedRPCTrackingEndTime != 0.0 && (TimeSeconds - ForcedRPCTrackingEndTime) > 0.0)
813     Если (!bTrackRecentRPCs)
815       Вызывает DisableRPCTracking(TimeSeconds)
818     Записывает в ForcedRPCTrackingEndTime значение 0.0
825   Если ((TimeSeconds - LastPerSecQuotaBegin) > 1.0)
828     Вызывает check(CounterPerSecHistory.Num() > 0)
830     Операция — LastCounterPerSecHistoryIdx++
831     Записывает в LastCounterPerSecHistoryIdx значение (LastCounterPerSecHistoryIdx >= CounterPerSecHistory.Num()) ? 0 : LastCounterPerSecHistoryIdx
833     Записывает в CounterPerSecHistory[LastCounterPerSecHistoryIdx] значение SecondCounter
835     Записывает в LastPerSecQuotaBegin значение TimeSeconds
838     Вызывает SecondCounter.ResetRPCCounters()
840     Объявляет — const TArray<int8>& NeededTimePeriods = DetectionSeverity[ActiveState].GetAllTimePeriods();
842     Вызывает RecalculatePeriodHistory(NeededTimePeriods, CounterPerPeriodHistory)
845     Операция — SecondsIncrementer++
849     Если (ActiveRPCTracking.Num() > 0 && (TimeSeconds - LastRPCTrackingClean) > (30.0 + FMath::FRandRange(0.0, 5.0)))
851       Вызывает ClearStaleRPCTracking(TimeSeconds)
855     Если (bRPCTrackingEnabled && AnalyticsVars.RPCTrackingAnalytics.Num() == AnalyticsVars.MaxRPCAnalytics && (TimeSeconds - LastAnalyticsThresholdRecalc) > (5.0 + FMath::FRandRange(0.0, 5.0)))
858       Записывает в LastAnalyticsThresholdRecalc значение TimeSeconds
859       Записывает в AnalyticsMinTimePerSecThreshold значение -1.0
861       Перебор — for (const TSharedPtr<FRPCAnalytics>& CurAnalytics : AnalyticsVars.RPCTrackingAnalytics)
863         Объявляет — double CurMaxTimePerSec = CurAnalytics->MaxTimePerSec;
865         Если (AnalyticsMinTimePerSecThreshold < 0.0 || CurMaxTimePerSec < AnalyticsMinTimePerSecThreshold)
867           Записывает в AnalyticsMinTimePerSecThreshold значение CurMaxTimePerSec
874 Записывает в LastPreTickDispatchTime значение TimeSeconds
```

<a id="sym-1486787"></a>

## FRPCDoSDetection::PostSequentialRPC

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 877 · function

```
void FRPCDoSDetection::PostSequentialRPC(EPostSequentialRPCType SequenceType,double TimeSeconds,FRPCDoSCounters * RPCCounter,FRPCTrackingInfo * RPCTrackingInfo)
```

AST · строки 877–989

```
880 Объявляет — using namespace UE::Net;
882 Объявляет — FPacketScope& PacketScope = GetPacketScope();
883 Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
884 Объявляет — const double StartTime = SequentialRPCScope.LastReceivedRPCTimeCache == 0.0 ? PacketScope.ReceivedPacketStartTime : SequentialRPCScope.LastReceivedRPCTimeCache;
887 Обновляет RPCCounter->AccumRPCTime операцией += с (TimeSeconds - StartTime)
889 Если (bRPCDoSAnalytics)
891   Объявляет — TArray<TSharedPtr<FRPCAnalytics>>& RPCTrackingAnalytics = AnalyticsVars.RPCTrackingAnalytics;
892   Объявляет — const bool bTrackingFull = RPCTrackingAnalytics.Num() == AnalyticsVars.MaxRPCAnalytics;
893   Объявляет — const bool bAnalyticsThreshold = !bTrackingFull || RPCCounter->AccumRPCTime > AnalyticsMinTimePerSecThreshold;
894   Объявляет — TSharedPtr<FRPCAnalytics>& RPCTrackingAnalyticsEntry = RPCTrackingInfo->RPCTrackingAnalyticsEntry;
898   Если (bAnalyticsThreshold && (!RPCTrackingAnalyticsEntry.IsValid() || bTrackingFull))
901     Если (RPCTrackingAnalyticsEntry.IsUnique())
903       Вызывает RPCTrackingAnalyticsEntry.Reset()
906     Если (!RPCTrackingAnalyticsEntry.IsValid())
908       Объявляет — int32 InsertIdx = INDEX_NONE;
910       Цикл — for (int32 AnalyticsIdx=0; AnalyticsIdx<RPCTrackingAnalytics.Num(); AnalyticsIdx++)
912         Объявляет — const TSharedPtr<FRPCAnalytics>& CurAnalytics = RPCTrackingAnalytics[AnalyticsIdx];
914         Если (CurAnalytics->RPCName == SequentialRPCScope.PostReceivedRPCName)
916           Записывает в RPCTrackingAnalyticsEntry значение CurAnalytics
917           Выходит из ближайшего цикла или switch — break;
920         Если (InsertIdx == INDEX_NONE && CurAnalytics->MaxTimePerSec < RPCCounter->AccumRPCTime)
922           Записывает в InsertIdx значение AnalyticsIdx
926       Если (!RPCTrackingAnalyticsEntry.IsValid())
929         Если (InsertIdx == INDEX_NONE)
931           Если (!bTrackingFull)
933             Записывает в InsertIdx значение RPCTrackingAnalytics.Num()
936         Иначе
936           Если (bTrackingFull)
938             Объявляет — const int32 EndIdx = FMath::Max(RPCTrackingAnalytics.Num() - 1, 0);
940             Вызывает RPCTrackingAnalytics.RemoveAt(EndIdx, EAllowShrinking::No)
943         Если (InsertIdx != INDEX_NONE)
945           Объявляет — TSharedPtr<FRPCAnalytics> NewRPCAnalytics = MakeShared<FRPCAnalytics>();
947           Записывает в RPCTrackingAnalyticsEntry значение RPCTrackingAnalytics.Insert_GetRef(MoveTemp(NewRPCAnalytics), InsertIdx)
950           Записывает в RPCTrackingAnalyticsEntry->RPCName значение SequentialRPCScope.PostReceivedRPCName
951           Записывает в RPCTrackingAnalyticsEntry->PlayerIP значение GetPlayerAddress()
952           Записывает в RPCTrackingAnalyticsEntry->PlayerUID значение GetPlayerUID()
959   Объявляет — FRPCAnalytics* RawAnalyticsEntry = RPCTrackingAnalyticsEntry.Get();
961   Если (RawAnalyticsEntry != nullptr)
963     Записывает в RawAnalyticsEntry->MaxCountPerSec значение FMath::Max(RawAnalyticsEntry->MaxCountPerSec, RPCCounter->RPCCounter)
965     Если (RPCCounter->AccumRPCTime > RawAnalyticsEntry->MaxTimePerSec)
967       Записывает в RawAnalyticsEntry->MaxTimePerSec значение RPCCounter->AccumRPCTime
968       Записывает в RawAnalyticsEntry->MaxTimeGameThreadCPU значение static_cast<uint8>(FPlatformTime::GetThreadCPUTime().CPUTimePctRelative)
971     Если (RPCTrackingInfo->BlockState == ERPCBlockState::Blocked)
973       Обновляет RawAnalyticsEntry->BlockedCount операцией += с SequentialRPCScope.PostReceivedRPCBlockCount
976     Если (SequenceType == EPostSequentialRPCType::PostPacket && SequentialRPCScope.bReceivedPacketRPCUnique)
978       Объявляет — const double PacketProcessTime = TimeSeconds - PacketScope.ReceivedPacketStartTime;
980       Если (PacketProcessTime > RawAnalyticsEntry->MaxSinglePacketRPCTime)
982         Записывает в RawAnalyticsEntry->MaxSinglePacketRPCTime значение PacketProcessTime
983         Записывает в RawAnalyticsEntry->SinglePacketRPCCount значение SequentialRPCScope.ReceivedPacketRPCCount
984         Записывает в RawAnalyticsEntry->SinglePacketGameThreadCPU значение static_cast<uint8>(FPlatformTime::GetThreadCPUTime().CPUTimePctRelative)
```

<a id="sym-1486788"></a>

## FRPCDoSDetection::PostReceivedRPCPacket

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 991 · function

```
void FRPCDoSDetection::PostReceivedRPCPacket(double TimeSeconds)
```

AST · строки 991–1029

```
993 Объявляет — using namespace UE::Net;
995 Объявляет — FTickScope& TickScope = GetTickScope();
996 Объявляет — FPacketScope& PacketScope = GetPacketScope();
997 Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
998 Объявляет — const double PacketProcessTime = TimeSeconds - PacketScope.ReceivedPacketStartTime;
1000 Обновляет TickScope.FrameCounter.AccumRPCTime операцией += с PacketProcessTime
1002 Если (SequentialRPCScope.PostReceivedRPCCounter != nullptr)
1004   Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
1006     Вызывает ensure(GRPCDoSScopeDebugging == 0 || (RPCTracking.Num() > 0 && ActiveRPCTracking.Num() > 0))
1009   Если (RPCTracking.Num() > 0 && ActiveRPCTracking.Num() > 0)
1011     Вызывает PostSequentialRPC(EPostSequentialRPCType::PostPacket, TimeSeconds, SequentialRPCScope.PostReceivedRPCCounter, SequentialRPCScope.PostReceivedRPCTracking)
1014     Ветка препроцессора — #if RPC_QUOTA_DEBUG
1015       Обновляет PostReceivedRPCCounter->DebugAccumRPCTime операцией += с (DebugReceivedRPCEndTime - DebugReceivedRPCStartTime)
1020 Вызывает TickScope.CondCheckTimeQuota(*this, TimeSeconds)
1022 Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
1023   Вызывает ensure(GRPCDoSScopeDebugging == 0 || SequentialRPCScopePrivate.IsActive())
1024   Вызывает ensure(GRPCDoSScopeDebugging == 0 || PacketScopePrivate.IsActive())
1025   Вызывает ensure(GRPCDoSScopeDebugging == 0 || TickScopePrivate.IsActive())
1028 Вызывает SequentialRPCScopePrivate.SetActive(false)
```

<a id="sym-1486789"></a>

## FRPCDoSDetection::TrackBlockedRPC

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1031 · function

```
void FRPCDoSDetection::TrackBlockedRPC(FName RPCName)
```

AST · строки 1031–1047

```
1033 Если (RPCName != CachedBlockedRPCName)
1035   Записывает в CachedBlockedRPCName значение RPCName
1036   Записывает в CachedBlockedRPCCount значение &BlockedRPCCounts.FindOrAdd(RPCName, 0)
1039 Операция — (*CachedBlockedRPCCount)++
1041 Если (BlockedRPCLogCounter < GMaxBlockedRPCLogs)
1043   Операция — BlockedRPCLogCounter++
1045   Вызывает UE_LOGF(LogNetCore, Log, "Blocked RPC: %ls", ToCStr(RPCName.ToString()))
```

<a id="sym-1486790"></a>

## FRPCDoSDetection::FlushBlockedRPCLogs

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1049 · function

```
void FRPCDoSDetection::FlushBlockedRPCLogs()
```

AST · строки 1049–1081

```
1051 Если (BlockedRPCLogCounter >= GMaxBlockedRPCLogs && BlockedRPCCounts.Num() > 0)
1053   Объявляет — TStringBuilder<2048> AggregateStr;
1055   Вызывает AggregateStr.Append(TEXT("Blocked RPCs: "))
1057   Объявляет — bool bFirst = true;
1059   Перебор — for (TPair<FName, int32>& Pair : BlockedRPCCounts)
1061     Если (Pair.Value > 0)
1063       Если (!bFirst)
1065         Вызывает AggregateStr.Append(TEXT(", "))
1068       Вызывает AggregateStr.Append(ToCStr(Pair.Key.ToString()))
1069       Вызывает AggregateStr.Appendf(TEXT(" (%i)"), Pair.Value)
1071       Записывает в Pair.Value значение 0
1073       Записывает в bFirst значение false
1077   Вызывает UE_LOGF(LogNetCore, Log, "%ls", ToCStr(AggregateStr.ToString()))
1080 Записывает в BlockedRPCLogCounter значение 0
```

<a id="sym-1486791"></a>

## FRPCDoSDetection::ResetBlockedRPCTracking

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1083 · function

```
void FRPCDoSDetection::ResetBlockedRPCTracking()
```

AST · строки 1083–1089

```
1085 Вызывает BlockedRPCCounts.Empty()
1086 Записывает в CachedBlockedRPCName значение NAME_None
1087 Записывает в CachedBlockedRPCCount значение nullptr
1088 Записывает в BlockedRPCLogCounter значение 0
```

<a id="sym-1486792"></a>

## FRPCDoSDetection::PostTickDispatch

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1091 · function

```
void FRPCDoSDetection::PostTickDispatch()
```

AST · строки 1091–1108

```
1093 Ветка препроцессора — #if RPC_DOS_DEV_STATS
1094   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RPCDoS_Checks)
1097 Объявляет — FTickScope& TickScope = GetTickScope();
1098 Объявляет — FRPCDoSCounters& FrameCounter = TickScope.FrameCounter;
1100 Если (FrameCounter.RPCCounter > 0)
1102   Вызывает SecondCounter.AccumulateCounter(FrameCounter)
1105 Вызывает FlushBlockedRPCLogs()
1107 Вызывает TickScopePrivate.SetActive(false)
```

<a id="sym-1486793"></a>

## FRPCDoSDetection::NotifyClose

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1110 · function

```
void FRPCDoSDetection::NotifyClose()
```

AST · строки 1110–1122

```
1112 Если (RPCDoSAnalyticsData.IsValid())
1114   Вызывает CachePlayerAddress()
1115   Вызывает CachePlayerUID()
1117   Записывает в AnalyticsVars.PlayerIP значение GetPlayerAddress()
1118   Записывает в AnalyticsVars.PlayerUID значение GetPlayerUID()
1120   Вызывает RPCDoSAnalyticsData->CommitAnalytics(AnalyticsVars)
```

<a id="sym-1486794"></a>

## FRPCDoSDetection::InitState

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1124 · function

```
void FRPCDoSDetection::InitState(double TimeSeconds)
```

AST · строки 1124–1137

```
1126 Если (bRPCTrackingEnabled != bTrackRecentRPCs)
1128   Если (bTrackRecentRPCs)
1130     Вызывает EnableRPCTracking(TimeSeconds)
1132   Иначе
1134     Вызывает DisableRPCTracking(TimeSeconds)
```

<a id="sym-1486795"></a>

## FRPCDoSDetection::CheckRPCTracking

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1139 · function

```
ERPCNotifyResult FRPCDoSDetection::CheckRPCTracking(const UFunction * Function,FName FunctionName)
```

AST · строки 1139–1274

```
1141 Объявляет — ERPCNotifyResult Result = ERPCNotifyResult::ExecuteRPC;
1142 Объявляет — bool bNewTracking = false;
1144 Если (!bHitchSuspendDetection)
1146   Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
1147   Объявляет — FRPCTrackingInfo& Tracking = SequentialRPCScope.FindOrAddRPCTracking(*this, Function, bNewTracking);
1148   Объявляет — const uint8 OldTrackedSecondIncrement = Tracking.LastTrackedSecondIncrement;
1150   Записывает в Tracking.LastTrackedSecondIncrement значение SecondsIncrementer
1152   Объявляет — FRPCDoSCounters& CurActiveCounter = Tracking.PerPeriodHistory[Tracking.GetCurrentHistoryIdx()];
1154   Если (bNewTracking)
1156     Записывает в Tracking.HistoryCount значение 1
1157     Записывает в Tracking.BlockState значение RPCBlockAllowList.Contains(FunctionName) ? ERPCBlockState::OnAllowList : ERPCBlockState::NotBlocked
1159   Иначе
1159     Если (OldTrackedSecondIncrement != SecondsIncrementer)
1161       Объявляет — const uint8 TimeDiff = (SecondsIncrementer > OldTrackedSecondIncrement) ? (SecondsIncrementer - OldTrackedSecondIncrement) : ((MAX_uint8 - OldTrackedSecondIncrement) + SecondsIncrementer);
1166       Если (TimeDiff < MaxRPCTrackingPeriod)
1168         Объявляет — const uint8 NumHistoryCarriedOver = FMath::Min((uint8)(MaxRPCTrackingPeriod - TimeDiff), Tracking.HistoryCount);
1170         Если (NumHistoryCarriedOver > 1)
1172           Объявляет — const uint8 OldHistoryIdx = OldTrackedSecondIncrement & 0xF;
1173           Объявляет — FRPCDoSCounters& OldActiveCounter = Tracking.PerPeriodHistory[OldHistoryIdx];
1174           Объявляет — const uint8 StopIdx = OldHistoryIdx - NumHistoryCarriedOver;
1178           Цикл — for (uint8 CurAccumIdx=OldHistoryIdx-1; CurAccumIdx!=StopIdx; CurAccumIdx--)
1180             Объявляет — const uint8 CorrectedAccumIdx = CurAccumIdx & 0xF;
1182             Вызывает Tracking.PerPeriodHistory[CorrectedAccumIdx].AccumulateCounter(OldActiveCounter)
1186         Записывает в Tracking.HistoryCount значение NumHistoryCarriedOver + 1
1188       Иначе
1190         Записывает в Tracking.HistoryCount значение 1
1193       Записывает в CurActiveCounter значение {}
1196   Операция — CurActiveCounter.RPCCounter++
1198   Если (SequentialRPCScope.bReceivedPacketRPCUnique && SequentialRPCScope.PostReceivedRPCName != NAME_None && SequentialRPCScope.PostReceivedRPCName != FunctionName)
1201     Записывает в SequentialRPCScope.bReceivedPacketRPCUnique значение false
1207   Если (SequentialRPCScope.PostReceivedRPCCounter == nullptr)
1209     Записывает в SequentialRPCScope.PostReceivedRPCName значение FunctionName
1210     Записывает в SequentialRPCScope.PostReceivedRPCTracking значение &Tracking
1211     Записывает в SequentialRPCScope.PostReceivedRPCCounter значение &CurActiveCounter
1213   Иначе
1213     Если (SequentialRPCScope.PostReceivedRPCCounter != &CurActiveCounter)
1215       Объявляет — const double CurTimeSeconds = FPlatformTime::Seconds();
1217       Вызывает PostSequentialRPC(EPostSequentialRPCType::MidPacket, CurTimeSeconds, SequentialRPCScope.PostReceivedRPCCounter, SequentialRPCScope.PostReceivedRPCTracking)
1220       Записывает в SequentialRPCScope.LastReceivedRPCTimeCache значение CurTimeSeconds
1222       Ветка препроцессора — #if RPC_QUOTA_DEBUG
1223         Обновляет SequentialRPCScope.PostReceivedRPCCounter->DebugAccumRPCTime операцией += с (SequentialRPCScope.DebugReceivedRPCEndTime - SequentialRPCScope.DebugReceivedRPCStartTime)
1227       Записывает в SequentialRPCScope.PostReceivedRPCName значение FunctionName
1228       Записывает в SequentialRPCScope.PostReceivedRPCTracking значение &Tracking
1229       Записывает в SequentialRPCScope.PostReceivedRPCCounter значение &CurActiveCounter
1230       Записывает в SequentialRPCScope.PostReceivedRPCBlockCount значение 0
1234   Если (!bNewTracking && SequentialRPCScope.PostReceivedRPCBlockCount == 0 && Tracking.BlockState != ERPCBlockState::OnAllowList)
1236     Объявляет — auto HasHitQuota = [&Tracking](int32 TimePeriod, int32 CountPerPeriod, double SecsPerPeriod) { const uint8 TargetPeriodOffset = FMath::Min((uint8)TimePeriod, Tracking.HistoryCount); const uint8 TargetPeriodIdx = (Tracking.GetCurrentHistoryIdx() - (TargetPeriodOffset - 1)) & 0xF; const FRPCDoSCounters& TargetPeriod = Tracking.PerPeriodHistory[TargetPeriodIdx]; return (CountPerPeriod != -1 && TargetPeriod.RPCCounter >= CountPerPeriod) || (SecsPerPeriod != 0.0 && TargetPeriod.AccumRPCTime >= SecsPerPeriod); };
1246     Объявляет — const bool bBlockRPC = GAllowRPCDoSDetectionBlocking == 1 && RPCRepeatLimitTimePeriod != -1 && HasHitQuota(RPCRepeatLimitTimePeriod, RPCRepeatLimitPerPeriod, RPCRepeatLimitSecsPerPeriod);
1249     Записывает в Tracking.BlockState значение bBlockRPC ? ERPCBlockState::Blocked : ERPCBlockState::NotBlocked
1252   Если (Tracking.BlockState == ERPCBlockState::Blocked)
1254     Операция — SequentialRPCScope.PostReceivedRPCBlockCount++
1256     Записывает в Result значение ERPCNotifyResult::BlockRPC
1259 Иначе
1261   Объявляет — TSharedPtr<FRPCTrackingInfo>* TrackingPtr = RPCTracking.Find(Function);
1263   Если (TrackingPtr != nullptr && TrackingPtr->IsValid() && TrackingPtr->Get()->BlockState == ERPCBlockState::Blocked)
1265     Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
1267     Операция — SequentialRPCScope.PostReceivedRPCBlockCount++
1269     Записывает в Result значение ERPCNotifyResult::BlockRPC
1273 Возвращает Result
```

<a id="sym-1486796"></a>

## FRPCDoSDetection::CheckRPCTracking::__anond691e1180302

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1237 · function

```
FRPCDoSDetection::CheckRPCTracking::__anond691e1180302(int32 TimePeriod, int32 CountPerPeriod, double SecsPerPeriod)
```

Лямбда AST · строки 1237–1244

```
1236 Захват лямбды — [&Tracking]
1238 Объявляет — const uint8 TargetPeriodOffset = FMath::Min((uint8)TimePeriod, Tracking.HistoryCount);
1239 Объявляет — const uint8 TargetPeriodIdx = (Tracking.GetCurrentHistoryIdx() - (TargetPeriodOffset - 1)) & 0xF;
1240 Объявляет — const FRPCDoSCounters& TargetPeriod = Tracking.PerPeriodHistory[TargetPeriodIdx];
1242 Возвращает (CountPerPeriod != -1 && TargetPeriod.RPCCounter >= CountPerPeriod) || (SecsPerPeriod != 0.0 && TargetPeriod.AccumRPCTime >= SecsPerPeriod)
```

<a id="sym-1486797"></a>

## FRPCDoSDetection::RecalculatePeriodHistory

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1276 · function

```
void FRPCDoSDetection::RecalculatePeriodHistory(const TArray<int8> & InTimePeriods,FRPCDoSCounters (& OutPerPeriodHistory)[16],int32 StartPerSecHistoryIdx)
```

AST · строки 1276–1301

```
1279 Если (StartPerSecHistoryIdx == INDEX_NONE)
1281   Записывает в StartPerSecHistoryIdx значение LastCounterPerSecHistoryIdx
1284 Перебор — for (int8 PeriodSeconds : InTimePeriods)
1286   Объявляет — FRPCDoSCounters& CurPeriod = OutPerPeriodHistory[PeriodSeconds-1];
1288   Вызывает CurPeriod.ResetRPCCounters()
1290   Цикл — for (int32 SecIdx=0; SecIdx<PeriodSeconds; SecIdx++)
1292     Объявляет — int32 PerSecHistoryIdx = StartPerSecHistoryIdx - SecIdx;
1294     Записывает в PerSecHistoryIdx значение (PerSecHistoryIdx < 0 ? CounterPerSecHistory.Num() + PerSecHistoryIdx : PerSecHistoryIdx)
1296     Вызывает check(PerSecHistoryIdx >= 0 && PerSecHistoryIdx < CounterPerSecHistory.Num())
1298     Вызывает CurPeriod.AccumulateCounter(CounterPerSecHistory[PerSecHistoryIdx])
```

<a id="sym-1486798"></a>

## FRPCDoSDetection::EnableRPCTracking

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1303 · function

```
void FRPCDoSDetection::EnableRPCTracking(double TimeSeconds)
```

AST · строки 1303–1349

```
1305 Записывает в bRPCTrackingEnabled значение true
1307 Если (LastRPCTrackingClean == 0.0)
1309   Записывает в LastRPCTrackingClean значение TimeSeconds
1313 Если (SequentialRPCScopePrivate.IsActive())
1315   Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
1316   Объявляет — FLightweightRPCTracking& LightweightRPCTracking = SequentialRPCScope.LightweightRPCTracking;
1320   Объявляет — bool bUniqueLightweightRPC = LightweightRPCTracking.Count > 0;
1321   Объявляет — const UFunction* FirstFunc = LightweightRPCTracking.RPC[0].Function;
1323   Цикл — for (int32 LWIdx=1; LWIdx<LightweightRPCTracking.Count; LWIdx++)
1325     Если (LightweightRPCTracking.RPC[LWIdx].Function != FirstFunc)
1327       Записывает в bUniqueLightweightRPC значение false
1328       Выходит из ближайшего цикла или switch — break;
1332   Если (bUniqueLightweightRPC)
1335     Вызывает SequentialRPCScope.CheckRPCTracking(*this, FirstFunc, FirstFunc->GetFName())
1337   Иначе
1340     Записывает в SequentialRPCScope.bReceivedPacketRPCUnique значение false
1343     Если (SequentialRPCScope.LastReceivedRPCTimeCache == 0.0)
1345       Записывает в SequentialRPCScope.LastReceivedRPCTimeCache значение TimeSeconds
```

<a id="sym-1486799"></a>

## FRPCDoSDetection::EnableForcedRPCTracking

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1351 · function

```
void FRPCDoSDetection::EnableForcedRPCTracking(const UFunction * Function,FName FunctionName,double TimeSeconds)
```

AST · строки 1351–1364

```
1353 Записывает в ForcedRPCTrackingEndTime значение TimeSeconds + ForcedRPCTrackingLength
1355 Вызывает EnableRPCTracking(TimeSeconds)
1358 Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
1360 Если (!SequentialRPCScope.bReceivedPacketRPCUnique)
1362   Вызывает CheckRPCTracking(Function, FunctionName)
```

<a id="sym-1486800"></a>

## FRPCDoSDetection::DisableRPCTracking

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1366 · function

```
void FRPCDoSDetection::DisableRPCTracking(double TimeSeconds)
```

AST · строки 1366–1372

```
1369 Записывает в bRPCTrackingEnabled значение false
1371 Вызывает ResetBlockedRPCTracking()
```

<a id="sym-1486801"></a>

## FRPCDoSDetection::ClearStaleRPCTracking

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1374 · function

```
void FRPCDoSDetection::ClearStaleRPCTracking(double TimeSeconds)
```

AST · строки 1374–1427

```
1376 Объявляет — int32 EndRemoveIdx = INDEX_NONE;
1378 Объявляет — auto BulkClear = [&EndRemoveIdx, &ActiveRPCTracking = ActiveRPCTracking](int32 StartRemoveIdx) { const int32 NumToRemove = (EndRemoveIdx - StartRemoveIdx) + 1; ActiveRPCTracking.RemoveAt(StartRemoveIdx, NumToRemove, EAllowShrinking::No); EndRemoveIdx = INDEX_NONE; };
1387 Объявляет — const int32 OrigNum = ActiveRPCTracking.Num();
1389 Цикл — for (int32 TrackIdx=ActiveRPCTracking.Num()-1; TrackIdx>=0; TrackIdx--)
1391   Объявляет — const FActiveRPCTrackingInfo& CurInfo = ActiveRPCTracking[TrackIdx];
1392   Объявляет — const uint8 CurSecondIncrement = CurInfo.TrackingInfo->LastTrackedSecondIncrement;
1393   Объявляет — const uint8 TimeDiff = (SecondsIncrementer > CurSecondIncrement) ? (SecondsIncrementer - CurSecondIncrement) : ((MAX_uint8 - CurSecondIncrement) + SecondsIncrementer);
1396   Если (TimeDiff > UE_ARRAY_COUNT(FRPCTrackingInfo::PerPeriodHistory))
1398     Если (EndRemoveIdx == INDEX_NONE)
1400       Записывает в EndRemoveIdx значение TrackIdx
1403     Объявляет — TSharedPtr<FRPCTrackingInfo>& TrackingInfoVal = RPCTracking.FindChecked(CurInfo.Key);
1405     Вызывает TrackingInfoVal.Reset()
1407   Иначе
1409     Если (EndRemoveIdx != INDEX_NONE)
1411       Вызывает BulkClear(TrackIdx + 1)
1416 Если (EndRemoveIdx != INDEX_NONE)
1418   Вызывает BulkClear(0)
1421 Если (ActiveRPCTracking.Num() != OrigNum)
1423   Вызывает ActiveRPCTracking.Reserve(FMath::Max(ActiveRPCTracking.Num(), DefaultActiveRPCTrackingSize))
1426 Записывает в LastRPCTrackingClean значение TimeSeconds
```

<a id="sym-1486802"></a>

## FRPCDoSDetection::ClearStaleRPCTracking::__anond691e1180402

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1379 · function

```
FRPCDoSDetection::ClearStaleRPCTracking::__anond691e1180402(int32 StartRemoveIdx)
```

Лямбда AST · строки 1379–1385

```
1378 Захват лямбды — [&EndRemoveIdx, &ActiveRPCTracking = ActiveRPCTracking]
1380 Объявляет — const int32 NumToRemove = (EndRemoveIdx - StartRemoveIdx) + 1;
1382 Вызывает ActiveRPCTracking.RemoveAt(StartRemoveIdx, NumToRemove, EAllowShrinking::No)
1384 Записывает в EndRemoveIdx значение INDEX_NONE
```

<a id="sym-1486803"></a>

## FRPCDoSDetection::CachePlayerAddress

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1429 · function

```
void FRPCDoSDetection::CachePlayerAddress()
```

AST · строки 1429–1435

```
1431 Если (CachedAddress.IsEmpty() && AddressFunc)
1433   Записывает в CachedAddress значение AddressFunc()
```

<a id="sym-1486804"></a>

## FRPCDoSDetection::CachePlayerUID

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1437 · function

```
void FRPCDoSDetection::CachePlayerUID()
```

AST · строки 1437–1443

```
1439 Если (CachedPlayerUID.IsEmpty() && PlayerUIDFunc)
1441   Записывает в CachedPlayerUID значение PlayerUIDFunc()
```

<a id="sym-1486805"></a>

## FRPCDoSDetection::SetAddressFunc

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1445 · function

```
void FRPCDoSDetection::SetAddressFunc(FGetRPCDoSAddress && InAddressFunc)
```

AST · строки 1445–1455

```
1447 Записывает в AddressFunc значение MoveTemp(InAddressFunc)
1449 Если (!CachedAddress.IsEmpty())
1451   Записывает в CachedAddress значение TEXT("")
1453   Вызывает CachePlayerAddress()
```

<a id="sym-1486806"></a>

## FRPCDoSDetection::SetPlayerUIDFunc

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1457 · function

```
void FRPCDoSDetection::SetPlayerUIDFunc(FGetRPCDoSPlayerUID && InPlayerUIDFunc)
```

AST · строки 1457–1467

```
1459 Записывает в PlayerUIDFunc значение MoveTemp(InPlayerUIDFunc)
1461 Если (!CachedPlayerUID.IsEmpty())
1463   Записывает в CachedPlayerUID значение TEXT("")
1465   Вызывает CachePlayerUID()
```

<a id="sym-1486807"></a>

## FRPCDoSDetection::SetKickPlayerFunc

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetection.cpp, строка 1469 · function

```
void FRPCDoSDetection::SetKickPlayerFunc(FRPCDoSKickPlayer && InKickPlayerFunc)
```

AST · строки 1469–1472

```
1471 Записывает в KickPlayerFunc значение MoveTemp(InKickPlayerFunc)
```

<a id="sym-1486808"></a>

## URPCDoSDetectionConfig::URPCDoSDetectionConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetectionConfig.cpp, строка 12 · function

```
URPCDoSDetectionConfig::URPCDoSDetectionConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1486809"></a>

## URPCDoSDetectionConfig::OverridePerObjectConfigSection

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetectionConfig.cpp, строка 17 · function

```
void URPCDoSDetectionConfig::OverridePerObjectConfigSection(FString & SectionName)
```

AST · строки 17–20

```
19 Записывает в SectionName значение GetName() + TEXT(" ") + GetConfigSectionName()
```

<a id="sym-1486810"></a>

## URPCDoSDetectionConfig::Get

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetectionConfig.cpp, строка 22 · function

```
URPCDoSDetectionConfig * URPCDoSDetectionConfig::Get(FName NetDriverName)
```

AST · строки 22–33

```
24 Объявляет — UClass* ClassRef = URPCDoSDetectionConfig::StaticClass();
25 Объявляет — URPCDoSDetectionConfig* ReturnVal = FindObject<URPCDoSDetectionConfig>(ClassRef, *NetDriverName.ToString());
27 Если (ReturnVal == nullptr)
29   Записывает в ReturnVal значение NewObject<URPCDoSDetectionConfig>(ClassRef, NetDriverName)
32 Возвращает ReturnVal
```

<a id="sym-1486811"></a>

## URPCDoSDetectionConfig::GetConfigSectionName

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetectionConfig.cpp, строка 35 · function

```
const TCHAR * URPCDoSDetectionConfig::GetConfigSectionName()
```

Возвращает результат TEXT с аргументами "RPCDoSDetection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("RPCDoSDetection")
```

<a id="sym-1486812"></a>

## URPCDoSDetectionConfig::OverridePerObjectConfigSection

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetectionConfig.h, строка 43 · prototype

```
void URPCDoSDetectionConfig::OverridePerObjectConfigSection(FString & SectionName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486809)

<a id="sym-1486813"></a>

## URPCDoSDetectionConfig::Get

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetectionConfig.h, строка 51 · prototype

```
URPCDoSDetectionConfig * URPCDoSDetectionConfig::Get(FName NetDriverName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486810)

Комментарий исходника

```
Singleton for getting a per-NetDriver instance of this config section/object

@param NetDriverName		The NetDriver name used for getting the correct config section
```

<a id="sym-1486814"></a>

## URPCDoSDetectionConfig::GetConfigSectionName

Source/Runtime/Net/Core/Private/Net/Core/Connection/RPCDoSDetectionConfig.h, строка 56 · prototype

```
const TCHAR * URPCDoSDetectionConfig::GetConfigSectionName()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486811)

Комментарий исходника

```
Returns the section name used by this class in the config file
```

<a id="sym-1486815"></a>

## FStateStruct::GetStateName

Source/Runtime/Net/Core/Private/Net/Core/Connection/StateStruct.cpp, строка 16 · function

```
FString FStateStruct::GetStateName() const
```

AST · строки 16–19

```
18 Возвращает StateName
```

<a id="sym-1486816"></a>

## UStatePerObjectConfig::Get

Source/Runtime/Net/Core/Private/Net/Core/Connection/StateStruct.cpp, строка 26 · function

```
const UStatePerObjectConfig * UStatePerObjectConfig::Get(FStateConfigParms ConfigParms)
```

AST · строки 26–70

```
28 Объявляет — FString& ConfigContext = ConfigParms.ConfigContext;
29 Объявляет — const TCHAR* ConfigSection = ConfigParms.ConfigSection;
30 Объявляет — UClass* ConfigClass = ConfigParms.ConfigClass;
32 Вызывает check(ConfigClass->IsChildOf(UStatePerObjectConfig::StaticClass()))
35 Объявляет — TStringBuilder<1024> FormattedName;
37 Вызывает FormattedName.Append(ToCStr(ConfigContext))
38 Вызывает FormattedName.AppendChar(TEXT('_'))
39 Вызывает FormattedName.Append(ToCStr(ConfigSection))
40 Вызывает FormattedName.AppendChar(TEXT('_'))
41 Вызывает FormattedName.Append(ToCStr(ConfigClass->GetFName().ToString()))
43 Объявляет — const TCHAR* FormattedNameStr = FormattedName.ToString();
44 Объявляет — UStatePerObjectConfig* ReturnVal = FindObject<UStatePerObjectConfig>(ConfigClass, FormattedNameStr);
46 Если (ReturnVal == nullptr)
48   Объявляет — TStringBuilder<1024> FullSection;
50   Если (!ConfigContext.IsEmpty())
52     Вызывает FullSection.Append(ToCStr(ConfigContext))
53     Вызывает FullSection.AppendChar(TEXT(' '))
56   Вызывает FullSection.Append(ToCStr(ConfigSection))
59   Объявляет — UStatePerObjectConfig* ArchetypeObj = GetArchetype(ConfigParms, FullSection.ToString(), FormattedNameStr);
61   Записывает в ReturnVal значение NewObject<UStatePerObjectConfig>(GetTransientPackage(), ConfigClass, FName(FormattedNameStr), RF_NoFlags, ArchetypeObj)
63   Записывает в ReturnVal->ConfigParms значение ConfigParms
65   Вызывает ReturnVal->LoadStateConfig()
66   Вызывает ReturnVal->AddToRoot()
69 Возвращает ReturnVal
```

<a id="sym-1486817"></a>

## UStatePerObjectConfig::GetArchetype

Source/Runtime/Net/Core/Private/Net/Core/Connection/StateStruct.cpp, строка 72 · function

```
UStatePerObjectConfig * UStatePerObjectConfig::GetArchetype(FStateConfigParms ConfigParms,FString FullSection,FString FormattedName)
```

AST · строки 72–90

```
74 Объявляет — UClass* ConfigClass = ConfigParms.ConfigClass;
76 Обновляет FormattedName операцией += с TEXT("_Archetype")
78 Объявляет — UStatePerObjectConfig* ReturnVal = FindObject<UStatePerObjectConfig>(ConfigClass, *FormattedName);
80 Если (ReturnVal == nullptr)
82   Записывает в ReturnVal значение NewObject<UStatePerObjectConfig>(GetTransientPackage(), ConfigClass, FName(FormattedName), RF_ArchetypeObject)
84   Записывает в ReturnVal->PerObjectConfigSection значение FullSection
86   Вызывает ReturnVal->InitConfigDefaults()
89 Возвращает ReturnVal
```

<a id="sym-1486818"></a>

## UStatePerObjectConfig::ApplyState

Source/Runtime/Net/Core/Private/Net/Core/Connection/StateStruct.cpp, строка 92 · function

```
void UStatePerObjectConfig::ApplyState(const FStructOnScope & ConfigState,FStateStruct * TargetState)
```

AST · строки 92–106

```
94 Объявляет — const UScriptStruct* BaseScriptStruct = ::Cast<const UScriptStruct>(ConfigState.GetStruct());
96 Вызывает check(BaseScriptStruct != nullptr)
98 Если (BaseScriptStruct != nullptr && TargetState != nullptr)
100   Объявляет — const FStateStruct* StructCast = reinterpret_cast<const FStateStruct*>(ConfigState.GetStructMemory());
102   Вызывает check(StructCast != nullptr)
104   Вызывает BaseScriptStruct->CopyScriptStruct(TargetState, StructCast)
```

<a id="sym-1486819"></a>

## UStatePerObjectConfig::RegisterStateConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/StateStruct.cpp, строка 108 · function

```
void UStatePerObjectConfig::RegisterStateConfig(const TArray<FString> & StateNames,TArray<TStructOnScope<FStateStruct>> & OutStates)
```

AST · строки 108–159

```
110 Вызывает OutStates.Empty()
112 Если (bEnabled)
114   Перебор — for (const FString& CurStateName : StateNames)
116     Объявляет — TStringBuilder<1024> CurSection;
118     Вызывает CurSection.Append(ToCStr(ConfigParms.ConfigSection))
119     Вызывает CurSection.AppendChar(TEXT('.'))
120     Вызывает CurSection.Append(ToCStr(CurStateName))
122     Объявляет — const TCHAR* CurSectionStr = CurSection.ToString();
123     Объявляет — TStructOnScope<FStateStruct>& CurState = OutStates.AddDefaulted_GetRef();
125     Вызывает CurState.InitializeFromChecked(FStructOnScope(ConfigParms.StateStruct))
128     Записывает в CurState->StateName значение CurStateName
130     Объявляет — bool bHasDefaults = CurState->InitConfigDefaults() == EInitStateDefaultsResult::Initialized;
131     Объявляет — bool bHasConfig = GConfig->DoesSectionExist(CurSectionStr, GEngineIni);
133     Если (bHasDefaults || bHasConfig)
135       Объявляет — bool bConfigSuccess = !bHasConfig || LoadStructConfig(CurState, CurSectionStr, *GEngineIni);
137       Если (bConfigSuccess)
139         Вызывает CurState->ApplyImpliedValues()
140         Вызывает CurState->ValidateConfig()
142       Иначе
144         Вызывает UE_LOGF(LogNetCore, Warning, "StatePerObjectConfig failed to load ini section: %ls", CurSectionStr)
147     Иначе
149       Вызывает OutStates.RemoveAt(OutStates.Num()-1, EAllowShrinking::No)
151       Вызывает UE_LOGF(LogNetCore, Warning, "StatePerObjectConfig could not load defaults or ini section, removing: %ls", CurSectionStr)
155   Ветка препроцессора — #if !UE_BUILD_SHIPPING
156     Вызывает RegisteredStateConfigs.Add({StateNames, OutStates})
```

<a id="sym-1486820"></a>

## UStatePerObjectConfig::OverridePerObjectConfigSection

Source/Runtime/Net/Core/Private/Net/Core/Connection/StateStruct.cpp, строка 161 · function

```
void UStatePerObjectConfig::OverridePerObjectConfigSection(FString & SectionName)
```

AST · строки 161–167

```
163 Если (!PerObjectConfigSection.IsEmpty())
165   Записывает в SectionName значение PerObjectConfigSection
```

<a id="sym-1486821"></a>

## UStatePerObjectConfig::LoadStructConfig

Source/Runtime/Net/Core/Private/Net/Core/Connection/StateStruct.cpp, строка 169 · function

```
bool UStatePerObjectConfig::LoadStructConfig(FStructOnScope & OutStruct,const TCHAR * SectionName,const TCHAR * InFilename)
```

AST · строки 169–217

```
171 Объявляет — bool bSuccess = false;
173 Если (OutStruct.IsValid())
175   Объявляет — FString ConfigFile = (InFilename != nullptr ? InFilename : GEngineIni);
176   Объявляет — TArray<FString> StructVars;
177   Объявляет — bool bFoundSection = GConfig->GetSection(SectionName, StructVars, ConfigFile);
179   Если (bFoundSection)
181     Записывает в bSuccess значение true
183     Перебор — for (const FString& CurVar : StructVars)
185       Объявляет — FString Var;
186       Объявляет — FString Value;
188       Если (CurVar.Split(TEXT("="), &Var, &Value))
190         Объявляет — FProperty* CurProp = OutStruct.GetStruct()->FindPropertyByName(*Var);
192         Если (CurProp != nullptr)
194           Если (CurProp->HasAllPropertyFlags(CPF_Config))
196             Вызывает CurProp->ImportText_InContainer(*Value, OutStruct.GetStructMemory(), nullptr, 0)
198           Иначе
200             Вызывает UE_LOGF(LogNetCore, Error, "LoadStructConfig: Ini property '%ls' is not a config property.", *Var)
203         Иначе
205           Вызывает UE_LOGF(LogNetCore, Error, "LoadStructConfig: Ini property '%ls' not found.", *Var)
211 Иначе
213   Вызывает UE_LOGF(LogNetCore, Error, "LoadStructConfig: OutStruct not set")
216 Возвращает bSuccess
```

<a id="sym-1486822"></a>

## UStatePerObjectConfig::DebugDump

Source/Runtime/Net/Core/Private/Net/Core/Connection/StateStruct.cpp, строка 220 · function

```
void UStatePerObjectConfig::DebugDump() const
```

AST · строки 220–284

```
222 Объявляет — UStruct* StateStruct = ConfigParms.StateStruct;
224 Вызывает UE_LOGF(LogNetCore, Log, "UStatePerObjectConfig::DebugDump: %ls", ToCStr(GetFullName()))
225 Вызывает UE_LOGF(LogNetCore, Log, " - ConfigContext: %ls", ToCStr(ConfigParms.ConfigContext))
226 Вызывает UE_LOGF(LogNetCore, Log, " - ConfigSection: %ls", ToCStr(ConfigParms.ConfigSection != nullptr ? ConfigParms.ConfigSection : TEXT("")))
227 Вызывает UE_LOGF(LogNetCore, Log, " - ConfigClass: %ls", ToCStr(ConfigParms.ConfigClass != nullptr ? ConfigParms.ConfigClass->GetFullName() : TEXT("")))
228 Вызывает UE_LOGF(LogNetCore, Log, " - StateStruct: %ls", ToCStr(StateStruct != nullptr ? StateStruct->GetFullName() : TEXT("")))
229 Вызывает UE_LOGF(LogNetCore, Log, " - bEnabled: %ls", (bEnabled ? TEXT("True") : TEXT("False")))
231 Если (StateStruct != nullptr)
233   Цикл — for (TFieldIterator<FProperty> It(GetClass()); It; ++It)
235     Объявляет — FString TextValue;
236     Вызывает It->ExportTextItem_InContainer(TextValue, this, nullptr, nullptr, PPF_DebugDump, nullptr)
238     Вызывает UE_LOGF(LogNetCore, Log, " - %ls: %ls", ToCStr(It->GetName()), ToCStr(TextValue))
242 Перебор — for (const FStateConfigRegister& CurStateRegister : RegisteredStateConfigs)
244   Объявляет — FString StateNamesVar = "UnknownStateNames";
247   Цикл — for (TFieldIterator<FProperty> It(GetClass()); It; ++It)
249     Объявляет — const uint8* PropAddr = It->ContainerPtrToValuePtr<uint8>(this);
251     Если (PropAddr == (uint8*)&CurStateRegister.StateNames)
253       Записывает в StateNamesVar значение It->GetName()
254       Выходит из ближайшего цикла или switch — break;
259   Вызывает UE_LOGF(LogNetCore, Log, " - %ls:", ToCStr(StateNamesVar))
261   Перебор — for (TStructOnScope<FStateStruct>& CurStateConfig : CurStateRegister.States)
263     Если (CurStateConfig.IsValid())
265       Вызывает UE_LOGF(LogNetCore, Log, "  - %ls:", ToCStr(CurStateConfig->GetStateName()))
267       Цикл — for (TFieldIterator<FProperty> It(CurStateConfig.GetStruct()); It; ++It)
269         Если (It->GetName() != TEXT("StateName"))
271           Объявляет — FString TextValue;
272           Вызывает It->ExportTextItem_InContainer(TextValue, CurStateConfig.Get(), nullptr, nullptr, PPF_DebugDump, nullptr)
274           Вызывает UE_LOGF(LogNetCore, Log, "   - %ls: %ls", ToCStr(It->GetName()), ToCStr(TextValue))
278     Иначе
280       Вызывает UE_LOGF(LogNetCore, Log, "  - *INVALID*")
```

<a id="sym-1486823"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPimpl::FPollerStatus::FPollerStatus

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 45 · function

```
UE::Net::FGlobalDirtyNetObjectTracker::FPimpl::FPollerStatus::FPollerStatus()
```

AST · строки 45–45

```
45 Инициализирует — : bIsActive(false), bNeedsGather(true)
45 Пустое тело функции.
```

<a id="sym-1486824"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPimpl::FPollerStatus::ClearStatus

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 47 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::FPimpl::FPollerStatus::ClearStatus()
```

AST · строки 47–50

```
49 Записывает в *this значение FPollerStatus()
```

<a id="sym-1486825"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 75 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty(FNetHandle NetHandle,const int32 StartRepIndex,const int32 EndRepIndex)
```

AST · строки 75–112

```
77 Если (Instance && Instance->PollerCount > 0)
79   Если (ensureMsgf(!Instance->bLockDirtyList, TEXT("MarkNetObjectStateDirty was called while the dirty list was set to read-only.")))
81     Если (Private::CVars::bUsePerPropertyDirtyTracking)
83       Объявляет — FDirtyPropertyStorage& Entry = Instance->DirtyObjectsAndProperties.FindOrAdd(NetHandle);
84       Если (EndRepIndex != INDEX_NONE)
86         Объявляет — const int32 WordCount = (int32)FNetBitArrayView::CalculateRequiredWordCount(EndRepIndex + 1);
87         Если (WordCount > Entry.Num())
89           Вызывает Entry.SetNumZeroed(WordCount)
91         Объявляет — FNetBitArrayView BitMask(Entry.GetData(), Entry.Num() * 32U, FNetBitArrayView::NoResetNoValidate);
92         Вызывает BitMask.SetBits(StartRepIndex, EndRepIndex - StartRepIndex + 1U)
95     Иначе
97       Вызывает Instance->DirtyObjects.Add(NetHandle)
103     Если (Instance->PollerCount > 1)
105       Вызывает Instance->Pollers.ForAllSetBits([](uint32 BitIndex) { Instance->PollerStatuses[BitIndex].bNeedsGather = true; })
```

<a id="sym-1486826"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty::__anon5edb6c5b0102

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 106 · function

```
UE::Net::FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty::__anon5edb6c5b0102(uint32 BitIndex)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Записывает в Instance->PollerStatuses[BitIndex].bNeedsGather значение true
```

<a id="sym-1486827"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::CreatePoller

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 114 · function

```
FGlobalDirtyNetObjectTracker::FPollHandle UE::Net::FGlobalDirtyNetObjectTracker::CreatePoller(FPreResetDelegate InPreResetDelegate)
```

AST · строки 114–141

```
116 Если (Instance)
118   Если (Instance->PollerCount >= Instance->AssignedHandleIndices.GetNumBits())
120     Вызывает Instance->AssignedHandleIndices.SetNumBits(Instance->PollerCount + 1U)
121     Вызывает Instance->Pollers.SetNumBits(Instance->PollerCount + 1U)
124   Объявляет — const uint32 HandleIndex = Instance->AssignedHandleIndices.FindFirstZero();
125   Если (!ensure(HandleIndex != FNetBitArrayBase::InvalidIndex))
127     Возвращает FPollHandle()
130   Вызывает Instance->AssignedHandleIndices.SetBit(HandleIndex)
131   Операция — ++Instance->PollerCount
133   Вызывает Instance->PollerStatuses.SetNum(Instance->PollerCount, EAllowShrinking::No)
134   Записывает в Instance->PollerStatuses[HandleIndex].bIsActive значение true
135   Записывает в Instance->PollerStatuses[HandleIndex].PreResetDelegate значение InPreResetDelegate
137   Возвращает FPollHandle(HandleIndex)
140 Возвращает FPollHandle()
```

<a id="sym-1486828"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::DestroyPoller

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 143 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::DestroyPoller(uint32 HandleIndex)
```

AST · строки 143–168

```
145 Если (HandleIndex == FPollHandle::InvalidIndex)
147   Завершает вызов без значения
150 Если (ensureMsgf((HandleIndex < Instance->AssignedHandleIndices.GetNumBits()) && Instance->AssignedHandleIndices.GetBit(HandleIndex), TEXT("Destroying unknown poller with handle index %u"), HandleIndex))
152   Вызывает Instance->AssignedHandleIndices.ClearBit(HandleIndex)
154   Объявляет — const uint32 PollerCalled = Instance->Pollers.GetBit(HandleIndex);
155   Вызывает ensureMsgf(PollerCalled == 0U, TEXT("Destroying poller that called GetDirtyNetObjects() but not ResetDirtyNetObjects()"))
156   Вызывает Instance->Pollers.ClearBit(HandleIndex)
158   Вызывает Instance->PollerStatuses[HandleIndex].ClearStatus()
160   Операция — --Instance->PollerCount
161   Если (Instance->PollerCount <= 0)
163     Вызывает Instance->DirtyObjects.Reset()
164     Вызывает Instance->DirtyObjectsAndProperties.Reset()
165     Записывает в Instance->bLockDirtyList значение false
```

<a id="sym-1486829"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::GetDirtyNetObjects

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 170 · function

```
const TSet<FNetHandle> & UE::Net::FGlobalDirtyNetObjectTracker::GetDirtyNetObjects(const FPollHandle & Handle)
```

Границы Ctags · строки 170–182

```
172 Если (Instance && Handle.IsValid())
174   Вызывает check(Instance->PollerStatuses[Handle.Index].bIsActive)
176   Вызывает Instance->Pollers.SetBit(Handle.Index)
177   Записывает в Instance->PollerStatuses[Handle.Index].bNeedsGather значение false
178   Возвращает Instance->DirtyObjects
181 Возвращает FPimpl::EmptyDirtyObjects
```

<a id="sym-1486830"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::GetDirtyNetObjectsAndProperties

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 184 · function

```
const FGlobalDirtyNetObjectTracker::FDirtyHandleAndPropertyMap & UE::Net::FGlobalDirtyNetObjectTracker::GetDirtyNetObjectsAndProperties(const FPollHandle & Handle)
```

Границы Ctags · строки 184–196

```
186 Если (Instance && Handle.IsValid())
188   Вызывает check(Instance->PollerStatuses[Handle.Index].bIsActive)
190   Вызывает Instance->Pollers.SetBit(Handle.Index)
191   Записывает в Instance->PollerStatuses[Handle.Index].bNeedsGather значение false
192   Возвращает Instance->DirtyObjectsAndProperties
195 Возвращает FPimpl::EmptyDirtyObjectsAndProperties
```

<a id="sym-1486831"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::LockDirtyListUntilReset

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 198 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::LockDirtyListUntilReset(const FPollHandle & Handle)
```

AST · строки 198–207

```
200 Если (Instance && Handle.IsValid())
202   Вызывает check(Instance->PollerStatuses[Handle.Index].bIsActive)
205   Записывает в Instance->bLockDirtyList значение true
```

<a id="sym-1486832"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::ResetDirtyNetObjects

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 209 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::ResetDirtyNetObjects(const FPollHandle & Handle)
```

AST · строки 209–239

```
211 Если (Instance && Handle.IsValid())
213   Вызывает check(Instance->PollerStatuses[Handle.Index].bIsActive)
215   Вызывает Instance->Pollers.ClearBit(Handle.Index)
217   Если (Instance->Pollers.IsNoBitSet())
219     Цикл — for (uint32 PollerIndex = 0; PollerIndex < Instance->PollerCount; ++PollerIndex)
221       Объявляет — FPimpl::FPollerStatus& PollerStatus = Instance->PollerStatuses[PollerIndex];
223       Если (PollerStatus.bIsActive && PollerStatus.bNeedsGather)
225         Вызывает PollerStatus.PreResetDelegate.ExecuteIfBound()
226         Вызывает Instance->Pollers.ClearBit(PollerIndex)
230       Записывает в PollerStatus.bNeedsGather значение true
233     Вызывает Instance->DirtyObjects.Reset()
234     Вызывает Instance->DirtyObjectsAndProperties.Reset()
237   Записывает в Instance->bLockDirtyList значение false
```

<a id="sym-1486833"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::ResetDirtyNetObjectsIfSinglePoller

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 241 · function

```
bool UE::Net::FGlobalDirtyNetObjectTracker::ResetDirtyNetObjectsIfSinglePoller(const FPollHandle & Handle)
```

AST · строки 241–263

```
243 Если (Instance && Handle.IsValid())
245   Вызывает check(Instance->PollerStatuses[Handle.Index].bIsActive)
247   Записывает в Instance->bLockDirtyList значение false
250   Если (Instance->AssignedHandleIndices.CountSetBits() == 1)
252     Вызывает check(Instance->Pollers.IsBitSet(Handle.Index))
254     Вызывает Instance->DirtyObjects.Reset()
255     Вызывает Instance->DirtyObjectsAndProperties.Reset()
256     Вызывает Instance->Pollers.ClearBit(Handle.Index)
258     Возвращает true
262 Возвращает false
```

<a id="sym-1486834"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::IsUsingPerPropertyDirtyTracking

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 265 · function

```
bool UE::Net::FGlobalDirtyNetObjectTracker::IsUsingPerPropertyDirtyTracking()
```

AST · строки 265–268

```
267 Возвращает UE::Net::Private::CVars::bUsePerPropertyDirtyTracking
```

<a id="sym-1486835"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::Init

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 270 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::Init()
```

AST · строки 270–274

```
272 Вызывает checkf(Instance == nullptr, TEXT("%s"), TEXT("Only one FGlobalDirtyNetObjectTracker instance may exist."))
273 Записывает в Instance значение new FGlobalDirtyNetObjectTracker::FPimpl()
```

<a id="sym-1486836"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::Deinit

Source/Runtime/Net/Core/Private/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.cpp, строка 276 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::Deinit()
```

AST · строки 276–280

```
278 Операция — delete Instance
279 Записывает в Instance значение nullptr
```

<a id="sym-1486837"></a>

## FDDoSDetection::FDDoSDetection

Source/Runtime/Net/Core/Private/Net/Core/Misc/DDoSDetection.cpp, строка 65 · function

```
FDDoSDetection::FDDoSDetection()
```

AST · строки 65–91

```
66 Инициализирует — : bDDoSDetection(false) , bDDoSAnalytics(false) , bHitFrameNonConnLimit(false) , bHitFrameNetConnLimit(false) , DetectionSeverity() , ActiveState(0) , WorstActiveState(0) , LastMetEscalationConditions(0.0) , bMetEscalationConditionsThisFrame(false) , bDDoSLogRestrictions(false) , DDoSLogSpamLimit(0) , LogHitCounter(0) , HitchTimeQuotaMS(-1) , HitchFrameTolerance(-1) , HitchFrameCount(0) , LastPerSecQuotaBegin(0.0) , CounterPerSecHistory() , LastCounterPerSecHistoryIdx(0) , StartFrameRecvTimestamp(0.0) , EndFrameRecvTimestamp(0.0) , StartFramePacketCount(0) , ExpectedFrameTime(0.0) , FrameAdjustment(0.f) , NotifySeverityEscalation()
90 Пустое тело функции.
```

<a id="sym-1486838"></a>

## FDDoSDetection::Init

Source/Runtime/Net/Core/Private/Net/Core/Misc/DDoSDetection.cpp, строка 93 · function

```
void FDDoSDetection::Init(int32 MaxTickRate)
```

AST · строки 93–98

```
95 Вызывает SetMaxTickRate(MaxTickRate)
97 Вызывает InitConfig()
```

<a id="sym-1486839"></a>

## FDDoSDetection::InitConfig

Source/Runtime/Net/Core/Private/Net/Core/Misc/DDoSDetection.cpp, строка 100 · function

```
void FDDoSDetection::InitConfig()
```

AST · строки 100–171

```
102 Объявляет — const TCHAR* DDoSSection = TEXT("DDoSDetection");
103 Объявляет — int32 HitchFrameTolerance32 = -1;
105 Вызывает GConfig->GetBool(DDoSSection, TEXT("bDDoSDetection"), bDDoSDetection, GEngineIni)
106 Вызывает GConfig->GetBool(DDoSSection, TEXT("bDDoSAnalytics"), bDDoSAnalytics, GEngineIni)
107 Вызывает GConfig->GetInt(DDoSSection, TEXT("DDoSLogSpamLimit"), DDoSLogSpamLimit, GEngineIni)
108 Вызывает GConfig->GetInt(DDoSSection, TEXT("HitchTimeQuotaMS"), HitchTimeQuotaMS, GEngineIni)
109 Вызывает GConfig->GetInt(DDoSSection, TEXT("HitchFrameTolerance"), HitchFrameTolerance32, GEngineIni)
111 Записывает в HitchFrameTolerance значение IntCastChecked<int8>(HitchFrameTolerance32)
112 Записывает в DDoSLogSpamLimit значение DDoSLogSpamLimit > 0 ? DDoSLogSpamLimit : 64
114 Вызывает DetectionSeverity.Empty()
116 Вызывает UE_LOGF(LogNetCore, Log, "DDoS detection status: detection enabled: %d analytics enabled: %d", bDDoSDetection, bDDoSAnalytics)
118 Если (bDDoSDetection)
120   Объявляет — TArray<FString> SeverityCatagories;
121   Объявляет — int32 HighestCooloffTime = 0;
123   Вызывает GConfig->GetArray(DDoSSection, TEXT("DetectionSeverity"), SeverityCatagories, GEngineIni)
125   Перебор — for (const FString& CurCategory : SeverityCatagories)
127     Объявляет — FString CurSection = FString(DDoSSection) + TEXT(".") + CurCategory;
129     Если (GConfig->DoesSectionExist(*CurSection, GEngineIni))
131       Объявляет — FDDoSStateConfig& CurState = DetectionSeverity.AddDefaulted_GetRef();
132       Объявляет — int32 EscalateTime32 = 0;
134       Записывает в CurState.SeverityCategory значение CurCategory
136       Вызывает GConfig->GetBool(*CurSection, TEXT("bSendEscalateAnalytics"), CurState.bSendEscalateAnalytics, GEngineIni)
137       Вызывает GConfig->GetInt(*CurSection, TEXT("EscalateQuotaPacketsPerSec"), CurState.EscalateQuotaPacketsPerSec, GEngineIni)
138       Вызывает GConfig->GetInt(*CurSection, TEXT("EscalateQuotaDisconnPacketsPerSec"), CurState.EscalateQuotaDisconnPacketsPerSec, GEngineIni)
139       Вызывает GConfig->GetInt(*CurSection, TEXT("EscalateQuotaBadPacketsPerSec"), CurState.EscalateQuotaBadPacketsPerSec, GEngineIni)
140       Вызывает GConfig->GetInt(*CurSection, TEXT("PacketLimitPerFrame"), CurState.PacketLimitPerFrame, GEngineIni)
141       Вызывает GConfig->GetInt(*CurSection, TEXT("PacketTimeLimitMSPerFrame"), CurState.PacketTimeLimitMSPerFrame, GEngineIni)
142       Вызывает GConfig->GetInt(*CurSection, TEXT("NetConnPacketTimeLimitMSPerFrame"), CurState.NetConnPacketTimeLimitMSPerFrame, GEngineIni)
143       Вызывает GConfig->GetInt(*CurSection, TEXT("CooloffTime"), CurState.CooloffTime, GEngineIni)
145       Если (GConfig->GetInt(*CurSection, TEXT("EscalateTimeQuotaMSPerFrame"), EscalateTime32, GEngineIni))
147         Записывает в CurState.EscalateTimeQuotaMSPerFrame значение IntCastChecked<int16>(EscalateTime32)
150       Записывает в HighestCooloffTime значение FMath::Max(HighestCooloffTime, CurState.CooloffTime)
152     Иначе
154       Вызывает UE_LOGF(LogNetCore, Warning, "DDoS detection could not find ini section: %ls", *CurSection)
158   Если (DetectionSeverity.Num() > 0)
160     Вызывает DetectionSeverity[ActiveState].ApplyState(*this)
162     Вызывает CounterPerSecHistory.SetNum(HighestCooloffTime)
164   Иначе
166     Вызывает UE_LOGF(LogNetCore, Warning, "DDoS detection enabled, but no DetectionSeverity states specified! Disabling.")
168     Записывает в bDDoSDetection значение false
```

<a id="sym-1486840"></a>

## FDDoSDetection::SetMaxTickRate

Source/Runtime/Net/Core/Private/Net/Core/Misc/DDoSDetection.cpp, строка 173 · function

```
void FDDoSDetection::SetMaxTickRate(int32 MaxTickRate)
```

AST · строки 173–176

```
175 Записывает в ExpectedFrameTime значение 1.0 / (MaxTickRate > 0.0 ? MaxTickRate : 30.0)
```

<a id="sym-1486841"></a>

## FDDoSDetection::UpdateSeverity

Source/Runtime/Net/Core/Private/Net/Core/Misc/DDoSDetection.cpp, строка 178 · function

```
void FDDoSDetection::UpdateSeverity(bool bEscalate)
```

AST · строки 178–260

```
180 Объявляет — int8 NewState = static_cast<int8>(FMath::Clamp(ActiveState + (bEscalate ? 1 : -1), 0, DetectionSeverity.Num()-1));
182 Если (NewState != ActiveState)
184   Объявляет — double CurTime = FPlatformTime::Seconds();
186   Если (bEscalate)
188     Записывает в LastMetEscalationConditions значение CurTime
190   Иначе
194     Объявляет — bool bCooloffReached = true;
196     Цикл с условием — while (bCooloffReached && NewState > 0)
198       Объявляет — FDDoSStateConfig& PrevState = DetectionSeverity[NewState-1];
199       Объявляет — int32 CurStateCooloffTime = DetectionSeverity[NewState].CooloffTime;
201       Вызывает check(CounterPerSecHistory.Num() >= CurStateCooloffTime)
203       Цикл — for (int32 SecondsDelta=0; SecondsDelta<CurStateCooloffTime; SecondsDelta++)
205         Объявляет — int32 CurIdx = LastCounterPerSecHistoryIdx - SecondsDelta;
207         Записывает в CurIdx значение (CurIdx < 0 ? CounterPerSecHistory.Num() + CurIdx : CurIdx)
209         Вызывает check(CurIdx >= 0 && CurIdx < CounterPerSecHistory.Num())
211         Объявляет — FDDoSPacketCounters& CurPerSecHistory = CounterPerSecHistory[CurIdx];
213         Если (PrevState.HasHitQuota(CurPerSecHistory, CurPerSecHistory.WorstFrameReceiveTimeMS))
216           Записывает в LastMetEscalationConditions значение CurTime - (double)SecondsDelta
218           Записывает в bCooloffReached значение false
219           Выходит из ближайшего цикла или switch — break;
223       Если (bCooloffReached)
225         Операция — NewState--
231   Объявляет — FDDoSStateConfig& OldState = DetectionSeverity[ActiveState];
232   Объявляет — FDDoSStateConfig& CurState = DetectionSeverity[NewState];
235   Записывает в bDDoSLogRestrictions значение NewState > 0
236   Записывает в ActiveState значение NewState
237   Записывает в bMetEscalationConditionsThisFrame значение false
239   Вызывает CurState.ApplyState(*this)
241   Если (FrameAdjustment > 0.f)
243     Вызывает CurState.ApplyAdjustedState(*this, FrameAdjustment)
247   Вызывает UE_LOGF(LogNetCore, Warning, "Updated DDoS detection severity from '%ls' to '%ls'", *OldState.SeverityCategory, *CurState.SeverityCategory)
250   Если (bEscalate && ActiveState > WorstActiveState)
252     Если (bDDoSAnalytics && CurState.bSendEscalateAnalytics)
254       Вызывает NotifySeverityEscalation.ExecuteIfBound(CurState.SeverityCategory)
257     Записывает в WorstActiveState значение ActiveState
```

<a id="sym-1486842"></a>

## FDDoSDetection::PreFrameReceive

Source/Runtime/Net/Core/Private/Net/Core/Misc/DDoSDetection.cpp, строка 262 · function

```
void FDDoSDetection::PreFrameReceive(float DeltaTime)
```

AST · строки 262–334

```
264 Если (bDDoSDetection)
266   Записывает в StartFrameRecvTimestamp значение FPlatformTime::Seconds()
267   Записывает в bMetEscalationConditionsThisFrame значение false
269   Если (HitchTimeQuotaMS > 0 && EndFrameRecvTimestamp != 0.0)
271     Объявляет — const double HitchTimeMS = (StartFrameRecvTimestamp - EndFrameRecvTimestamp) * 1000.0;
273     Если ((((int32)HitchTimeMS) - HitchTimeQuotaMS) > 0)
275       Операция — HitchFrameCount++
277       Вызывает UE_LOGF(LogNetCore, Verbose, "Detected '%i' successive hitches outside NetDriver Tick. Last Hitch: %fms (Max: %ims)", HitchFrameCount, HitchTimeMS, HitchTimeQuotaMS)
280     Иначе
282       Записывает в HitchFrameCount значение 0
287   Записывает в FrameAdjustment значение static_cast<float>((HitchFrameCount > 0 && HitchFrameCount > HitchFrameTolerance) ? 1.0 : (double)DeltaTime / ExpectedFrameTime)
289   Если (ActiveState > 0 && CooloffTime > 0 && (float)(StartFrameRecvTimestamp - LastMetEscalationConditions) > (float)CooloffTime)
291     Вызывает UpdateSeverity(false)
294   Вызывает DetectionSeverity[ActiveState].ApplyAdjustedState(*this, FMath::Max(0.25f, FrameAdjustment))
296   Если (((StartFrameRecvTimestamp - LastPerSecQuotaBegin) - 1.0) > 0.0)
298     Вызывает UE_CLOGF(DroppedPacketCounter > 0, LogNetCore, Warning, "DDoS Detection dropped '%i' packets during last second (bHitFrameNonConnLimit: %i, bHitFrameNetConnLimit: %i, " "DetectionSeverity: %ls).", DroppedPacketCounter, (int32)bHitFrameNonConnLimit, (int32)bHitFrameNetConnLimit, *DetectionSeverity[ActiveState].SeverityCategory)
305     Вызывает check(CounterPerSecHistory.Num() > 0)
307     Операция — LastCounterPerSecHistoryIdx++
308     Записывает в LastCounterPerSecHistoryIdx значение (LastCounterPerSecHistoryIdx >= CounterPerSecHistory.Num()) ? 0 : LastCounterPerSecHistoryIdx
310     Записывает в CounterPerSecHistory[LastCounterPerSecHistoryIdx] значение *this
313     Записывает в LastPerSecQuotaBegin значение StartFrameRecvTimestamp
314     Записывает в NonConnPacketCounter значение 0
315     Записывает в NetConnPacketCounter значение 0
316     Записывает в BadPacketCounter значение 0
317     Записывает в ErrorPacketCounter значение 0
318     Записывает в DroppedPacketCounter значение 0
319     Записывает в WorstFrameReceiveTimeMS значение 0
322   Записывает в StartFramePacketCount значение NonConnPacketCounter
324   Если (LogHitCounter >= DDoSLogSpamLimit)
326     Вызывает UE_LOGF(LogNetCore, Warning, "Previous frame hit DDoS LogHitCounter limit - hit count: %i (Max: %i)", LogHitCounter, DDoSLogSpamLimit)
330   Записывает в LogHitCounter значение 0
331   Записывает в bHitFrameNonConnLimit значение false
332   Записывает в bHitFrameNetConnLimit значение false
```

<a id="sym-1486843"></a>

## FDDoSDetection::PostFrameReceive

Source/Runtime/Net/Core/Private/Net/Core/Misc/DDoSDetection.cpp, строка 336 · function

```
void FDDoSDetection::PostFrameReceive()
```

AST · строки 336–350

```
338 Если (bDDoSDetection)
341   Вызывает CheckNonConnQuotasAndLimits()
344   Записывает в EndFrameRecvTimestamp значение FPlatformTime::Seconds()
346   Объявляет — int32 FrameReceiveTimeMS = (int32)((EndFrameRecvTimestamp - StartFrameRecvTimestamp) * 1000.0);
348   Записывает в WorstFrameReceiveTimeMS значение FMath::Max(FrameReceiveTimeMS, WorstFrameReceiveTimeMS)
```

<a id="sym-1486844"></a>

## FDDoSDetection::CheckNonConnQuotasAndLimits

Source/Runtime/Net/Core/Private/Net/Core/Misc/DDoSDetection.cpp, строка 352 · function

```
bool FDDoSDetection::CheckNonConnQuotasAndLimits()
```

AST · строки 352–380

```
354 Объявляет — bool bReturnVal = false;
355 Объявляет — double CurTime = FPlatformTime::Seconds();
356 Объявляет — int32 TimePassedMS = (int32)((CurTime - StartFrameRecvTimestamp) * 1000.0);
358 Если (HasHitQuota(*this, TimePassedMS))
360   Вызывает UpdateSeverity(true)
363 Иначе
363   Если (!bMetEscalationConditionsThisFrame && ActiveState > 0)
365     Объявляет — const int32 PrevState = ActiveState - 1;
367     Если (DetectionSeverity[PrevState].HasHitQuota(*this, TimePassedMS))
369       Записывает в LastMetEscalationConditions значение CurTime
370       Записывает в bMetEscalationConditionsThisFrame значение true
376 Записывает в bReturnVal значение PacketLimitPerFrame == 0 || (PacketLimitPerFrame > 0 && (NonConnPacketCounter - StartFramePacketCount) >= PacketLimitPerFrame)
377 Записывает в bReturnVal значение bReturnVal || (PacketTimeLimitMSPerFrame > 0 && TimePassedMS > PacketTimeLimitMSPerFrame)
379 Возвращает bReturnVal
```

<a id="sym-1486845"></a>

## FGuidReferences::FGuidReferences

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 16 · function

```
FGuidReferences::FGuidReferences(FBitReader & InReader,FBitReaderMark & InMark,const TSet<FNetworkGUID> & InUnmappedGUIDs,const TSet<FNetworkGUID> & InMappedDynamicGUIDs,const int32 InParentIndex,const int32 InCmdIndex,UPackageMap * InPackageMap)
```

AST · строки 16–35

```
24 Инициализирует — : ParentIndex(InParentIndex) , CmdIndex(InCmdIndex) , UnmappedGUIDs(InUnmappedGUIDs) , MappedDynamicGUIDs(InMappedDynamicGUIDs) , Array(nullptr) , PackageMap(InPackageMap)
31 Записывает в NumBufferBits значение UE_PTRDIFF_TO_INT32(InReader.GetPosBits() - InMark.GetPos())
32 Вызывает InMark.Copy(InReader, Buffer)
34 Вызывает TrackAllUnmappedGUIDs()
```

<a id="sym-1486846"></a>

## FGuidReferences::FGuidReferences

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 37 · function

```
FGuidReferences::FGuidReferences(const FGuidReferences & Other)
```

AST · строки 37–53

```
38 Инициализирует — : ParentIndex(Other.ParentIndex) , CmdIndex(Other.CmdIndex) , NumBufferBits(Other.NumBufferBits) , UnmappedGUIDs(Other.UnmappedGUIDs) , MappedDynamicGUIDs(Other.MappedDynamicGUIDs) , Buffer(Other.Buffer) , Array(nullptr) , PackageMap(Other.PackageMap)
47 Если (Other.Array)
49   Записывает в Array значение new FGuidReferencesMap(*Other.Array)
52 Вызывает TrackAllUnmappedGUIDs()
```

<a id="sym-1486847"></a>

## FGuidReferences::operator =

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 55 · function

```
FGuidReferences & FGuidReferences::operator =(FGuidReferences && Other)
```

Границы Ctags · строки 55–76

```
57 Если (this != &Other)
59   Операция — delete Array
61   Записывает в ParentIndex значение Other.ParentIndex
62   Записывает в CmdIndex значение Other.CmdIndex
63   Записывает в NumBufferBits значение Other.NumBufferBits
64   Записывает в UnmappedGUIDs значение MoveTemp(Other.UnmappedGUIDs)
65   Записывает в MappedDynamicGUIDs значение MoveTemp(Other.MappedDynamicGUIDs)
66   Записывает в Buffer значение MoveTemp(Other.Buffer)
67   Записывает в Array значение Other.Array
68   Записывает в PackageMap значение Other.PackageMap
70   Записывает в Other.Array значение nullptr
71   Записывает в Other.NumBufferBits значение 0
72   Вызывает Other.PackageMap.Reset()
75 Возвращает *this
```

<a id="sym-1486848"></a>

## FGuidReferences::FGuidReferences

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 78 · function

```
FGuidReferences::FGuidReferences(FGuidReferences && Other)
```

AST · строки 78–91

```
79 Инициализирует — : ParentIndex(Other.ParentIndex) , CmdIndex(Other.CmdIndex) , NumBufferBits(Other.NumBufferBits) , UnmappedGUIDs(MoveTemp(Other.UnmappedGUIDs)) , MappedDynamicGUIDs(MoveTemp(Other.MappedDynamicGUIDs)) , Buffer(MoveTemp(Other.Buffer)) , Array(Other.Array) , PackageMap(Other.PackageMap)
88 Записывает в Other.Array значение nullptr
89 Записывает в Other.NumBufferBits значение 0
90 Вызывает Other.PackageMap.Reset()
```

<a id="sym-1486849"></a>

## FGuidReferences::~FGuidReferences

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 93 · function

```
FGuidReferences::~FGuidReferences()
```

AST · строки 93–107

```
95 Операция — delete Array
97 Если (UE::Net::Private::bRemapStableSubobjects)
99   Если (UPackageMap* LocalPackageMap = PackageMap.Get())
101     Перебор — for (const FNetworkGUID NetGUID : UnmappedGUIDs)
103       Вызывает LocalPackageMap->RemoveUnmappedNetGUIDReference(NetGUID)
```

<a id="sym-1486850"></a>

## FGuidReferences::AddUnmappedGUID

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 109 · function

```
void FGuidReferences::AddUnmappedGUID(FNetworkGUID InGUID)
```

AST · строки 109–121

```
111 Объявляет — bool bIsAlreadyInSet = false;
112 Вызывает UnmappedGUIDs.Add(InGUID, &bIsAlreadyInSet)
114 Если (!bIsAlreadyInSet && UE::Net::Private::bRemapStableSubobjects)
116   Если (UPackageMap* LocalPackageMap = PackageMap.Get())
118     Вызывает PackageMap->AddUnmappedNetGUIDReference(InGUID)
```

<a id="sym-1486851"></a>

## FGuidReferences::RemoveUnmappedGUID

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 123 · function

```
void FGuidReferences::RemoveUnmappedGUID(FNetworkGUID InGUID)
```

AST · строки 123–136

```
125 Объявляет — int32 NumRemoved = UnmappedGUIDs.Remove(InGUID);
127 Если (NumRemoved > 0 && UE::Net::Private::bRemapStableSubobjects)
129   Вызывает ensureMsgf(NumRemoved == 1, TEXT("FGuidReferences::RemoveUnmappedGUID: removed more than one GUID from UnmappedGUIDs set."))
131   Если (UPackageMap* LocalPackageMap = PackageMap.Get())
133     Вызывает PackageMap->RemoveUnmappedNetGUIDReference(InGUID)
```

<a id="sym-1486852"></a>

## FGuidReferences::UpdateUnmappedGUIDs

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 138 · function

```
bool FGuidReferences::UpdateUnmappedGUIDs(UPackageMap * InPackageMap,UObject * OriginalObject,const FProperty * Property,int32 AbsOffset)
```

AST · строки 138–180

```
140 Вызывает checkf(InPackageMap != nullptr, TEXT("FGuidReferences::UpdateUnmappedGUIDs: invalid PackageMap"))
142 Объявляет — bool bMappedSomeGUIDs = false;
144 Цикл — for (auto UnmappedIt = UnmappedGUIDs.CreateIterator(); UnmappedIt; ++UnmappedIt)
146   Объявляет — const FNetworkGUID& GUID = *UnmappedIt;
148   Если (InPackageMap->IsGUIDBroken(GUID, false))
150     Вызывает UE_LOGF(LogNetCore, Warning, "FGuidReferences::UpdateUnmappedGUIDs: Broken GUID. NetGuid: %ls", *GUID.ToString())
151     Вызывает InPackageMap->RemoveUnmappedNetGUIDReference(GUID)
152     Вызывает UnmappedIt.RemoveCurrent()
153     Переходит к следующей итерации — continue;
156   Объявляет — UObject* Object = InPackageMap->GetObjectFromNetGUID(GUID, false);
158   Если (Object != nullptr)
160     Вызывает UE_LOGF(LogNetCore, VeryVerbose, "FGuidReferences::UpdateUnmappedGUIDs: REMOVED unmapped property: Offset: %i, Guid: %ls, PropName: %ls, ObjName: %ls", AbsOffset, *GUID.ToString(), *Property->GetName(), *Object->GetName())
162     Если (GUID.IsDynamic())
165       Вызывает MappedDynamicGUIDs.Add(GUID)
169     Вызывает InPackageMap->RemoveUnmappedNetGUIDReference(GUID)
170     Вызывает UnmappedIt.RemoveCurrent()
171     Записывает в bMappedSomeGUIDs значение true
173     Ветка препроцессора — #if WITH_PUSH_MODEL
174       Вызывает MARK_PROPERTY_DIRTY_UNSAFE(OriginalObject, ParentIndex)
179 Возвращает bMappedSomeGUIDs
```

<a id="sym-1486853"></a>

## FGuidReferences::TrackAllUnmappedGUIDs

Source/Runtime/Net/Core/Private/Net/Core/Misc/GuidReferences.cpp, строка 182 · function

```
void FGuidReferences::TrackAllUnmappedGUIDs() const
```

AST · строки 182–194

```
184 Если (UE::Net::Private::bRemapStableSubobjects)
186   Если (UPackageMap* LocalPackageMap = PackageMap.Get())
188     Перебор — for (const FNetworkGUID UnmappedGUID : UnmappedGUIDs)
190       Вызывает LocalPackageMap->AddUnmappedNetGUIDReference(UnmappedGUID)
```

<a id="sym-1486854"></a>

## UE::Net::IsSpecialNetConditionGroup

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetConditionGroupManager.cpp, строка 12 · function

```
bool UE::Net::IsSpecialNetConditionGroup(FName NetConditionGroup)
```

AST · строки 12–15

```
14 Возвращает NetConditionGroup == NetGroupOwner || NetConditionGroup == NetGroupReplay
```

<a id="sym-1486855"></a>

## UE::Net::FNetConditionGroupManager::RegisterSubObjectInGroup

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetConditionGroupManager.cpp, строка 17 · function

```
void UE::Net::FNetConditionGroupManager::RegisterSubObjectInGroup(UObject * SubObject,FName NetConditionGroup)
```

AST · строки 17–24

```
19 Вызывает check(IsValid(SubObject))
20 Вызывает checkf(!NetConditionGroup.IsNone(), TEXT("%s was registered with invalid netcondition group NONE"), *GetNameSafe(SubObject))
22 Объявляет — FSubObjectGroupInfo& SubObjectInfo = SubObjectGroupMap.FindOrAdd(SubObject);
23 Вызывает SubObjectInfo.NetGroups.AddUnique(NetConditionGroup)
```

<a id="sym-1486856"></a>

## UE::Net::FNetConditionGroupManager::RegisterSubObjectInMultipleGroups

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetConditionGroupManager.cpp, строка 26 · function

```
void UE::Net::FNetConditionGroupManager::RegisterSubObjectInMultipleGroups(UObject * SubObject,TArrayView<FName> NetConditionGroups)
```

AST · строки 26–37

```
28 Вызывает check(IsValid(SubObject))
30 Объявляет — FSubObjectGroupInfo& SubObjectInfo = SubObjectGroupMap.FindOrAdd(SubObject);
32 Перебор — for (FName GroupName : NetConditionGroups)
34   Вызывает checkf(!GroupName.IsNone(), TEXT("%s was registered with invalid netcondition group NONE"), *GetNameSafe(SubObject))
35   Вызывает SubObjectInfo.NetGroups.AddUnique(GroupName)
```

<a id="sym-1486857"></a>

## UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromGroup

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetConditionGroupManager.cpp, строка 39 · function

```
void UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromGroup(UObject * SubObject,FName NetConditionGroup)
```

AST · строки 39–54

```
41 Вызывает check(SubObject)
42 Объявляет — const FObjectKey SubObjectKey = SubObject;
44 Если (FSubObjectGroupInfo* SubObjectInfo = SubObjectGroupMap.Find(SubObjectKey))
46   Вызывает SubObjectInfo->NetGroups.RemoveSingleSwap(NetConditionGroup)
48   Если (SubObjectInfo->NetGroups.Num() == 0)
51     Вызывает SubObjectGroupMap.Remove(SubObjectKey)
```

<a id="sym-1486858"></a>

## UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromMultipleGroups

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetConditionGroupManager.cpp, строка 56 · function

```
void UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromMultipleGroups(UObject * SubObject,TArrayView<FName> NetConditionGroups)
```

AST · строки 56–74

```
58 Вызывает check(SubObject)
59 Объявляет — const FObjectKey SubObjectKey = SubObject;
61 Если (FSubObjectGroupInfo* SubObjectInfo = SubObjectGroupMap.Find(SubObjectKey))
63   Перебор — for (FName GroupName : NetConditionGroups)
65     Вызывает SubObjectInfo->NetGroups.RemoveSingleSwap(GroupName)
68   Если (SubObjectInfo->NetGroups.Num() == 0)
71     Вызывает SubObjectGroupMap.Remove(SubObjectKey)
```

<a id="sym-1486859"></a>

## UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromAllGroups

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetConditionGroupManager.cpp, строка 76 · function

```
void UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromAllGroups(UObject * SubObject)
```

AST · строки 76–80

```
78 Вызывает check(SubObject)
79 Вызывает SubObjectGroupMap.Remove(SubObject)
```

<a id="sym-1486860"></a>

## UE::Net::FNetConditionGroupManager::CountBytes

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetConditionGroupManager.cpp, строка 82 · function

```
void UE::Net::FNetConditionGroupManager::CountBytes(FArchive & Ar) const
```

Передаёт управление SubObjectGroupMap.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает SubObjectGroupMap.CountBytes(Ar)
```

<a id="sym-1486861"></a>

## UE::Net::FScopedNetContextRPC::FScopedNetContextRPC

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetContext.cpp, строка 11 · function

```
UE::Net::FScopedNetContextRPC::FScopedNetContextRPC()
```

Выполняет присваивание FNetContext::bIsInRPCStack из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в FNetContext::bIsInRPCStack значение true
```

<a id="sym-1486862"></a>

## UE::Net::FScopedNetContextRPC::~FScopedNetContextRPC

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetContext.cpp, строка 16 · function

```
UE::Net::FScopedNetContextRPC::~FScopedNetContextRPC()
```

AST · строки 16–20

```
18 Вызывает checkSlow(FNetContext::bIsInRPCStack)
19 Записывает в FNetContext::bIsInRPCStack значение false
```

<a id="sym-1486863"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1486864"></a>

## UE::Net::FSubObjectRegistry::AddSubObjectUnique

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetSubObjectRegistry.cpp, строка 11 · function

```
FSubObjectRegistry::EResult UE::Net::FSubObjectRegistry::AddSubObjectUnique(UObject * InSubObject,ELifetimeCondition InNetCondition)
```

AST · строки 11–29

```
13 Вызывает check(InSubObject)
15 Объявляет — const FEntry SubObjectEntry(InSubObject, InNetCondition);
17 Объявляет — const int32 CurrentIndex = Registry.Find(SubObjectEntry);
18 Если (CurrentIndex == INDEX_NONE)
20   Вызывает Registry.Add(SubObjectEntry)
21   Возвращает EResult::NewEntry
23 Иначе
26   Объявляет — const FEntry& ActiveEntry = Registry[CurrentIndex];
27   Возвращает (ActiveEntry.NetCondition == InNetCondition) ? EResult::AlreadyRegistered : EResult::NetConditionConflict
```

<a id="sym-1486865"></a>

## UE::Net::FSubObjectRegistry::GetNetCondition

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetSubObjectRegistry.cpp, строка 31 · function

```
ELifetimeCondition UE::Net::FSubObjectRegistry::GetNetCondition(UObject * InSubObject) const
```

AST · строки 31–35

```
33 Объявляет — const int32 CurrentIndex = Registry.IndexOfByKey(InSubObject);
34 Возвращает CurrentIndex == INDEX_NONE ? COND_Max : Registry[CurrentIndex].NetCondition
```

<a id="sym-1486866"></a>

## UE::Net::FSubObjectRegistry::RemoveSubObject

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetSubObjectRegistry.cpp, строка 37 · function

```
bool UE::Net::FSubObjectRegistry::RemoveSubObject(UObject * InSubObject)
```

AST · строки 37–46

```
39 Объявляет — int32 Index = Registry.IndexOfByKey(InSubObject);
40 Если (Index != INDEX_NONE)
42   Вызывает Registry.RemoveAt(Index)
43   Возвращает true
45 Возвращает false
```

<a id="sym-1486867"></a>

## UE::Net::FSubObjectRegistry::IsSubObjectInRegistry

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetSubObjectRegistry.cpp, строка 48 · function

```
bool UE::Net::FSubObjectRegistry::IsSubObjectInRegistry(const UObject * SubObject) const
```

AST · строки 48–51

```
50 Возвращает Registry.FindByKey(SubObject) != nullptr
```

<a id="sym-1486868"></a>

## UE::Net::FSubObjectRegistry::CleanRegistryIndexes

Source/Runtime/Net/Core/Private/Net/Core/Misc/NetSubObjectRegistry.cpp, строка 53 · function

```
void UE::Net::FSubObjectRegistry::CleanRegistryIndexes(const TArrayView<int32> & IndexesToClean)
```

AST · строки 53–76

```
55 Ветка препроцессора — #if !UE_BUILD_SHIPPING
57   Объявляет — int32 LastRemovedIndex = INT32_MAX;
60 Цикл — for (int32 i=IndexesToClean.Num()-1; i >= 0; --i)
62   Объявляет — const int32 IndexToRemove = IndexesToClean[i];
64   Ветка препроцессора — #if !UE_BUILD_SHIPPING
65     Объявляет — const bool bIsSorted = IndexToRemove < LastRemovedIndex;
66     Вызывает ensureMsgf(bIsSorted, TEXT("CleanRegistryIndexes did not receive a sorted array. Index value %d (position %d) was >= then Index value %d (position %d)"), LastRemovedIndex, i + 1, IndexToRemove, i)
67     Записывает в LastRemovedIndex значение IndexToRemove
68     Если (!bIsSorted)
70       Переходит к следующей итерации — continue;
74   Вызывает Registry.RemoveAtSwap(IndexToRemove)
```

<a id="sym-1486869"></a>

## operator <<

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 47 · function

```
FArchive & operator <<(FArchive & Ar,FPacketStageData & StageData)
```

Границы Ctags · строки 47–50

```
49 Возвращает Ar << StageData.SizeBits << StageData.StageCRC
```

<a id="sym-1486870"></a>

## FPacketStageData::ToString

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 52 · function

```
FString FPacketStageData::ToString() const
```

AST · строки 52–55

```
54 Возвращает FString::Printf(TEXT("(SizeBits: %i, StageCRC: %08X)"), SizeBits, StageCRC)
```

<a id="sym-1486871"></a>

## operator <<

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 70 · function

```
FArchive & operator <<(FArchive & Ar,FPacketAuditData & AuditData)
```

Границы Ctags · строки 70–73

```
72 Возвращает Ar << AuditData.SizeBits << AuditData.StageMap
```

<a id="sym-1486872"></a>

## FPacketAuditData::ToString

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 75 · function

```
FString FPacketAuditData::ToString(int32 BaseIndent) const
```

AST · строки 75–100

```
77 Объявляет — FString ReturnVal;
78 Объявляет — FString IndentStr;
80 Цикл — for (int32 i=0; i<BaseIndent; i++)
82   Обновляет IndentStr операцией += с TEXT("\t")
85 Обновляет ReturnVal операцией += с IndentStr + TEXT("(\r\n")
86 Обновляет ReturnVal операцией += с IndentStr + FString::Printf(TEXT("\tSizeBits: %i,\r\n"), SizeBits)
87 Обновляет ReturnVal операцией += с IndentStr + TEXT("\tStageMap:\r\n")
88 Обновляет ReturnVal операцией += с IndentStr + TEXT("\t(\r\n")
90 Цикл — for (TMap<FString, FPacketStageData>::TConstIterator It(StageMap); It; ++It)
92   Обновляет ReturnVal операцией += с IndentStr + FString::Printf(TEXT("\t\t(StageName: %s, StageData: %s),\r\n"), *It.Key(), *It.Value().ToString())
96 Обновляет ReturnVal операцией += с IndentStr + TEXT("\t)\r\n")
97 Обновляет ReturnVal операцией += с IndentStr + TEXT(")")
99 Возвращает ReturnVal
```

<a id="sym-1486873"></a>

## FSharedMemoryReader::FSharedMemoryReader

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 143 · function

```
FSharedMemoryReader::FSharedMemoryReader(uint8 * InData)
```

AST · строки 143–151

```
145 Записывает в MemSizeData значение (uint32*)InData
146 Записывает в MemPayloadData значение InData + sizeof(uint32)
148 Вызывает check(*MemSizeData <= (AUDIT_MAPPING_SIZE - sizeof(uint32)))
150 Вызывает this->SetIsLoading(true)
```

<a id="sym-1486874"></a>

## FSharedMemoryReader::TotalSize

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 153 · function

```
int64 FSharedMemoryReader::TotalSize()
```

AST · строки 153–156

```
155 Возвращает *MemSizeData
```

<a id="sym-1486875"></a>

## FSharedMemoryReader::Serialize

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 158 · function

```
void FSharedMemoryReader::Serialize(void * Data,int64 Num)
```

AST · строки 158–172

```
160 Если (Num > 0 && !IsError())
162   Если (Offset + Num <= TotalSize())
164     Вызывает FMemory::Memcpy(Data, MemPayloadData + Offset, Num)
165     Обновляет Offset операцией += с Num
167   Иначе
169     Вызывает SetError()
```

<a id="sym-1486876"></a>

## FSharedMemoryWriter::FSharedMemoryWriter

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 194 · function

```
FSharedMemoryWriter::FSharedMemoryWriter(uint8 * InData)
```

AST · строки 194–202

```
196 Записывает в MemSizeData значение (uint32*)InData
197 Записывает в MemPayloadData значение InData + sizeof(uint32)
199 Вызывает this->SetIsSaving(true)
201 Записывает в *MemSizeData значение 0
```

<a id="sym-1486877"></a>

## FSharedMemoryWriter::TotalSize

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 204 · function

```
int64 FSharedMemoryWriter::TotalSize()
```

AST · строки 204–207

```
206 Возвращает *MemSizeData
```

<a id="sym-1486878"></a>

## FSharedMemoryWriter::Serialize

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 209 · function

```
void FSharedMemoryWriter::Serialize(void * Data,int64 Num)
```

AST · строки 209–221

```
211 Вызывает check(Offset + Num < (AUDIT_MAPPING_SIZE - sizeof(uint32)))
213 Если (Num > 0)
215   Вызывает FMemory::Memcpy(MemPayloadData + Offset, Data, Num)
217   Обновляет Offset операцией += с Num
219   Записывает в *MemSizeData значение IntCastChecked<uint32>(Offset)
```

<a id="sym-1486879"></a>

## FPacketAudit::FPacketAudit

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 237 · function

```
FPacketAudit::FPacketAudit(FPlatformProcess::FSemaphore * InGameMutex)
```

AST · строки 237–263

```
238 Инициализирует — : GameMutex(InGameMutex)
240 Ветка препроцессора — #if !UE_BUILD_SHIPPING
241   Записывает в SharedMutex значение FPlatformProcess::NewInterprocessSynchObject(AUDIT_MUTEX_NAME, true)
243   Объявляет — FString SendMemName = FString(AUDIT_MUTEX_NAME) + (GIsServer ? TEXT("Server") : TEXT("Client")) + TEXT("Send");
244   Объявляет — FString ReceiveMemName = FString(AUDIT_MUTEX_NAME) + (GIsServer ? TEXT("Client") : TEXT("Server")) + TEXT("Send");
246   Записывает в SendSharedMemory значение FPlatformMemory::MapNamedSharedMemoryRegion(SendMemName, true, (FPlatformMemory::ESharedMemoryAccess::Read | FPlatformMemory::ESharedMemoryAccess::Write), AUDIT_MAPPING_SIZE)
249   Записывает в ReceiveSharedMemory значение FPlatformMemory::MapNamedSharedMemoryRegion(ReceiveMemName, true, (FPlatformMemory::ESharedMemoryAccess::Read | FPlatformMemory::ESharedMemoryAccess::Write), AUDIT_MAPPING_SIZE)
254   Если (SendSharedMemory == nullptr || ReceiveSharedMemory == nullptr)
256     Вызывает LowLevelFatalError(TEXT("You need to run UnrealEngine as administrator, for packet auditing to work."))
257     Завершает вызов без значения
260   Объявляет — FSharedMemoryWriter WipeSendSharedMemory((uint8*)SendSharedMemory->GetAddress());
261   Объявляет — FSharedMemoryWriter WipeReceiveSharedMemory((uint8*)ReceiveSharedMemory->GetAddress());
```

<a id="sym-1486880"></a>

## FPacketAudit::~FPacketAudit

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 265 · function

```
FPacketAudit::~FPacketAudit()
```

AST · строки 265–284

```
267 Ветка препроцессора — #if !UE_BUILD_SHIPPING
268   Вызывает check(GameMutex != nullptr)
269   Вызывает check(SharedMutex != nullptr)
270   Вызывает check(SendSharedMemory != nullptr)
271   Вызывает check(ReceiveSharedMemory != nullptr)
273   Вызывает GameMutex->Unlock()
275   Вызывает FPlatformProcess::DeleteInterprocessSynchObject(GameMutex)
276   Вызывает FPlatformProcess::DeleteInterprocessSynchObject(SharedMutex)
278   Записывает в GameMutex значение nullptr
279   Записывает в SharedMutex значение nullptr
281   Вызывает FPlatformMemory::UnmapNamedSharedMemoryRegion(SendSharedMemory)
282   Вызывает FPlatformMemory::UnmapNamedSharedMemoryRegion(ReceiveSharedMemory)
```

<a id="sym-1486881"></a>

## FPacketAudit::Init

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 286 · function

```
void FPacketAudit::Init()
```

AST · строки 286–307

```
288 Ветка препроцессора — #if !UE_BUILD_SHIPPING
289   Если (GPacketAuditor == nullptr && FParse::Param(FCommandLine::Get(), TEXT("PacketAudit")))
291     Объявляет — FString MutexName = FString(AUDIT_MUTEX_NAME) + (GIsServer ? TEXT("ServerProcess") : TEXT("ClientProcess"));
292     Объявляет — FPlatformProcess::FSemaphore* CurGameMutex = FPlatformProcess::NewInterprocessSynchObject(MutexName, true);
294     Если (CurGameMutex->TryLock(1))
296       Записывает в GPacketAuditor значение new FPacketAudit(CurGameMutex)
298     Иначе
300       Вызывает UE_LOGF(LogNetCore, Log, "%ls", *(FString("Packet auditor already active for a game ") + (GIsServer ? TEXT("server") : TEXT("client")) + TEXT(", can't start multiple instances.")))
303       Вызывает FPlatformProcess::DeleteInterprocessSynchObject(CurGameMutex)
```

<a id="sym-1486882"></a>

## FPacketAudit::Destruct

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 309 · function

```
void FPacketAudit::Destruct()
```

AST · строки 309–315

```
311 Ветка препроцессора — #if !UE_BUILD_SHIPPING
312   Операция — delete GPacketAuditor
313   Записывает в GPacketAuditor значение nullptr
```

<a id="sym-1486883"></a>

## FPacketAudit::AddStage_Internal

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 317 · function

```
void FPacketAudit::AddStage_Internal(FString StageName,FBitWriter & OutPacket,bool bByteAligned)
```

AST · строки 317–332

```
319 Ветка препроцессора — #if !UE_BUILD_SHIPPING
320   Если (GPendingSendPacket.Writer == nullptr)
322     Записывает в GPendingSendPacket.Writer значение &OutPacket
325   Вызывает check(GPendingSendPacket.Writer == &OutPacket)
327   Объявляет — FPacketStageData& StageData = GPendingSendPacket.StageMap.Add(StageName);
329   Записывает в StageData.SizeBits значение IntCastChecked<uint32>(bByteAligned ? (OutPacket.GetNumBytes() * 8) : OutPacket.GetNumBits())
330   Записывает в StageData.StageCRC значение PacketCRC(OutPacket.GetData(), StageData.SizeBits)
```

<a id="sym-1486884"></a>

## FPacketAudit::CheckStage_Internal

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 334 · function

```
void FPacketAudit::CheckStage_Internal(FString StageName,FBitReader & InPacket,bool bByteAligned)
```

AST · строки 334–399

```
336 Ветка препроцессора — #if !UE_BUILD_SHIPPING
338   Объявляет — FScopedAuditAccess AuditScope(*this);
339   Объявляет — FPacketAuditData* AuditData = GReceivePacketAudits.Find(GCurrentReceivePacket);
341   Если (AuditData != nullptr)
343     Объявляет — FPacketStageData* StageData = AuditData->StageMap.Find(StageName);
345     Если (StageData != nullptr)
347       Объявляет — uint32 BitsLeft = IntCastChecked<uint8>(bByteAligned ? ((InPacket.GetNumBytes() * 8) - InPacket.GetPosBits()) : InPacket.GetBitsLeft());
349       Если (BitsLeft == StageData->SizeBits)
351         Объявляет — uint32 PacketStageCRC = PacketCRC(InPacket.GetData(), BitsLeft);
353         Если (PacketStageCRC == StageData->StageCRC)
355           Вызывает AuditData->StageMap.Remove(StageName)
357           Если (AuditData->StageMap.Num() == 0)
359             Вызывает GReceivePacketAudits.Remove(GCurrentReceivePacket)
361             Записывает в GLastReceivePacket значение GCurrentReceivePacket
364         Иначе
366           Вызывает DumpAuditData(AuditScope, GCurrentReceivePacket)
367           Вызывает LowLevelFatalError(TEXT("%s: Expected Stage CRC '%08X', got Stage CRC '%08X'."), *StageName, StageData->StageCRC, PacketStageCRC)
371       Иначе
373         Вызывает DumpAuditData(AuditScope, GCurrentReceivePacket)
374         Вызывает LowLevelFatalError(TEXT("%s: Expected '%i' bits left, got '%i'."), *StageName, StageData->SizeBits, BitsLeft)
377     Иначе
379       Вызывает DumpAuditData(AuditScope, GCurrentReceivePacket)
380       Вызывает LowLevelFatalError(TEXT("%s: Could not find StageName."), *StageName)
383   Иначе
385     Вызывает DumpAuditData(AuditScope, GCurrentReceivePacket)
387     Если (GLastReceivePacket == GCurrentReceivePacket)
389       Вызывает LowLevelFatalError(TEXT("%s: Already finished proccesing all stages from packet."), *StageName)
391     Иначе
393       Вызывает LowLevelFatalError(TEXT("%s: Failed to find packet CRC: %08X. Duplicate/resent packet?"), *StageName, GCurrentReceivePacket)
```

<a id="sym-1486885"></a>

## FPacketAudit::NotifyLowLevelSend_Internal

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 401 · function

```
void FPacketAudit::NotifyLowLevelSend_Internal(FBitWriter & OutPacket)
```

AST · строки 401–436

```
403 Ветка препроцессора — #if !UE_BUILD_SHIPPING
404   Если (GPendingSendPacket.Writer != nullptr)
409     Объявляет — uint32 OutSizeBits = IntCastChecked<uint32>(OutPacket.GetNumBits());
411     Если (OutSizeBits > 0)
413       Объявляет — uint32 OutPacketCRC = PacketCRC(OutPacket.GetData(), OutSizeBits);
416       Объявляет — FScopedAuditAccess AuditScope(*this);
419       Вызывает check(!GSendPacketAudits.Contains(OutPacketCRC))
422       Вызывает check(GSendPacketAudits.Num() < AUDIT_MAX_PACKETS)
424       Объявляет — FPacketAuditData& AuditData = GSendPacketAudits.Add(OutPacketCRC);
426       Записывает в AuditData.SizeBits значение OutSizeBits
428       Записывает в AuditData.StageMap значение GPendingSendPacket.StageMap
432     Записывает в GPendingSendPacket.Writer значение nullptr
433     Вызывает GPendingSendPacket.StageMap.Empty()
```

<a id="sym-1486886"></a>

## FPacketAudit::NotifyLowLevelReceive_Internal

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 438 · function

```
void FPacketAudit::NotifyLowLevelReceive_Internal(FBitReader & InPacket)
```

AST · строки 438–444

```
440 Ветка препроцессора — #if !UE_BUILD_SHIPPING
441   Записывает в GCurrentReceivePacket значение PacketCRC(InPacket.GetData(), IntCastChecked<uint32>(InPacket.GetNumBits()))
442   Записывает в GLastReceivePacket значение 0
```

<a id="sym-1486887"></a>

## FPacketAudit::PacketCRC

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 446 · function

```
uint32 FPacketAudit::PacketCRC(uint8 * Data,uint32 DataLenBits)
```

AST · строки 446–465

```
448 Объявляет — uint32 ReturnVal = 0;
450 Если (DataLenBits > 0)
452   Объявляет — uint32 PacketByteSize = (DataLenBits + 7) >> 3;
453   Объявляет — uint8* PacketData = new uint8[PacketByteSize];
455   Записывает в PacketData[PacketByteSize-1] значение 0
457   Вызывает appBitsCpy(PacketData, 0, Data, 0, DataLenBits)
459   Записывает в ReturnVal значение FCrc::MemCrc32(PacketData, PacketByteSize)
461   Операция — delete[] PacketData
464 Возвращает ReturnVal
```

<a id="sym-1486888"></a>

## FPacketAudit::DumpAuditData

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 468 · function

```
void FPacketAudit::DumpAuditData(FScopedAuditAccess & AuditLock,uint32 InPacketCRC)
```

AST · строки 468–493

```
470 Объявляет — FString FinalLogStr = (InPacketCRC != 0 ? FString::Printf(TEXT("PacketCRC: %08X,\r\n"), InPacketCRC) : TEXT(""));
472 Обновляет FinalLogStr операцией += с TEXT("GSendPacketAudits:\r\n(\r\n")
474 Цикл — for (TMap<uint32, FPacketAuditData>::TConstIterator It(GSendPacketAudits); It; ++It)
476   Обновляет FinalLogStr операцией += с FString::Printf(TEXT("\tPacketCRC: %08X,\r\n"), It.Key())
477   Обновляет FinalLogStr операцией += с TEXT("\tAuditData:\r\n")
478   Обновляет FinalLogStr операцией += с It.Value().ToString(1) + TEXT("\r\n")
481 Обновляет FinalLogStr операцией += с TEXT("),\r\nGReceivePacketAudits:\r\n(\r\n")
483 Цикл — for (TMap<uint32, FPacketAuditData>::TConstIterator It(GReceivePacketAudits); It; ++It)
485   Обновляет FinalLogStr операцией += с FString::Printf(TEXT("\tPacketCRC: %08X,\r\n"), It.Key())
486   Обновляет FinalLogStr операцией += с TEXT("\tAuditData:\r\n")
487   Обновляет FinalLogStr операцией += с It.Value().ToString(1) + TEXT("\r\n")
490 Обновляет FinalLogStr операцией += с TEXT(")")
492 Вызывает UE_LOGF(LogNetCore, Log, "%ls", *FinalLogStr)
```

<a id="sym-1486889"></a>

## FPacketAudit::FScopedAuditAccess::FScopedAuditAccess

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 496 · function

```
FPacketAudit::FScopedAuditAccess::FScopedAuditAccess(FPacketAudit & InAuditor)
```

Границы Ctags · строки 496–508

```
499 Вызывает Auditor.SharedMutex->Lock()
502 Объявляет — FSharedMemoryReader SendReader((uint8*)Auditor.SendSharedMemory->GetAddress());
503 Объявляет — FSharedMemoryReader ReceiveReader((uint8*)Auditor.ReceiveSharedMemory->GetAddress());
505 Операция — SendReader << GSendPacketAudits
506 Операция — ReceiveReader << GReceivePacketAudits
```

<a id="sym-1486890"></a>

## FPacketAudit::FScopedAuditAccess::~FScopedAuditAccess

Source/Runtime/Net/Core/Private/Net/Core/Misc/PacketAudit.cpp, строка 510 · function

```
FPacketAudit::FScopedAuditAccess::~FScopedAuditAccess()
```

Границы Ctags · строки 510–521

```
513 Объявляет — FSharedMemoryWriter SendWriter((uint8*)Auditor.SendSharedMemory->GetAddress());
514 Объявляет — FSharedMemoryWriter ReceiveWriter((uint8*)Auditor.ReceiveSharedMemory->GetAddress());
516 Операция — SendWriter << GSendPacketAudits
517 Операция — ReceiveWriter << GReceivePacketAudits
520 Вызывает Auditor.SharedMutex->Unlock()
```

<a id="sym-1486891"></a>

## FResizableCircularQueueTestUtil::VerifyQueueIntegrity

Source/Runtime/Net/Core/Private/Net/Core/Misc/ResizableCircularQueueTests.cpp, строка 14 · function

```
bool FResizableCircularQueueTestUtil::VerifyQueueIntegrity(const QueueT & Queue,QueueT::ElementT ExpectedValueAtFront,QueueT::ElementT Increment)
```

AST · строки 14–29

```
16 Объявляет — bool bSuccess = true;
17 Объявляет — SIZE_T Offset = Queue.Count() - 1;
19 Объявляет — QueueT::ElementT ExpectedValue = ExpectedValueAtFront;
22 Цикл — for (SIZE_T It = 0, EndIt = Queue.Count(); It < EndIt; ++It)
24   Записывает в bSuccess значение bSuccess && (ExpectedValue == Queue.PeekAtOffset(It))
25   Обновляет ExpectedValue операцией += с Increment
28 Возвращает bSuccess
```

<a id="sym-1486892"></a>

## FResizableCircularQueueTestUtil::OverideHeadAndTail

Source/Runtime/Net/Core/Private/Net/Core/Misc/ResizableCircularQueueTests.cpp, строка 31 · function

```
void FResizableCircularQueueTestUtil::OverideHeadAndTail(QueueT & Queue,uint32 Head,uint32 Tail)
```

AST · строки 31–35

```
33 Записывает в Queue.Head значение Head
34 Записывает в Queue.Tail значение Tail
```

<a id="sym-1486893"></a>

## FResizableCircularQueueTest::RunTest

Source/Runtime/Net/Core/Private/Net/Core/Misc/ResizableCircularQueueTests.cpp, строка 38 · function

```
bool FResizableCircularQueueTest::RunTest(const FString & Parameters)
```

AST · строки 38–299

```
40 Операция — typedef FResizableCircularQueueTestUtil::QueueT::ElementT ElementT;
44 Объявляет — FResizableCircularQueueTestUtil::QueueT Q(0);
46 Вызывает TestEqual(TEXT("Test empty - Size"), Q.Count(), SIZE_T(0))
47 Вызывает TestTrue(TEXT("Test empty - IsEmpty"), Q.IsEmpty())
48 Вызывает TestEqual(TEXT("Test empty - Capacity"), Q.AllocatedCapacity(), SIZE_T(0))
53 Объявляет — const ElementT ElementsToPush = 8;
55 Объявляет — FResizableCircularQueueTestUtil::QueueT Q(ElementsToPush);
57 Цикл — for (ElementT It=0; It < ElementsToPush; ++It)
59   Вызывает Q.Enqueue(It)
62 Вызывает TestEqual(TEXT("Test Push to Capacity - Size"), Q.Count(), ElementsToPush)
63 Вызывает TestEqual(TEXT("Test Push to Capacity - Capacity"), Q.AllocatedCapacity(), ElementsToPush)
64 Вызывает TestTrue(TEXT("Test Push to Capacity - Expected"), FResizableCircularQueueTestUtil::VerifyQueueIntegrity(Q, 0, 1))
69 Объявляет — const ElementT InitialQueueCapacity = 32;
71 Объявляет — FResizableCircularQueueTestUtil::QueueT Q(InitialQueueCapacity);
73 Цикл — for (ElementT It=0; It < InitialQueueCapacity; ++It)
75   Вызывает Q.Enqueue(It)
77 Вызывает Q.Pop()
78 Вызывает Q.Enqueue(InitialQueueCapacity)
79 Вызывает Q.Enqueue(InitialQueueCapacity + 1)
81 Вызывает TestEqual(TEXT("Test Push over Capacity - Size"), Q.Count(), InitialQueueCapacity+1)
82 Вызывает TestTrue(TEXT("Test Push over Capacity - Capacity"), Q.AllocatedCapacity() >= InitialQueueCapacity+1)
83 Вызывает TestTrue(TEXT("Test Push over Capacity - Expected"), FResizableCircularQueueTestUtil::VerifyQueueIntegrity(Q, 1, 1))
88 Объявляет — const ElementT ElementsToPush = 256;
89 Объявляет — const SIZE_T ElementPopMod = 16;
90 Объявляет — const SIZE_T ExpectedSize = 256 - ElementPopMod;
91 Объявляет — const SIZE_T ExpectedCapacity = 256;
93 Объявляет — FResizableCircularQueueTestUtil::QueueT Q(4);
95 Объявляет — uint32 ExpectedPoppedValue = 0;
96 Цикл — for (ElementT It = 0; It < ElementsToPush; ++It)
98   Вызывает Q.Enqueue(It)
99   Вызывает TestEqual(TEXT("Test Push and pop - Push"), It, Q.PeekAtOffset(Q.Count() - 1))
101   Если (It % ElementPopMod == 0)
103     Объявляет — const uint32 PoppedValue = Q.PeekAtOffset(0);
104     Вызывает TestEqual(TEXT("Test Push and pop - Pop"), ExpectedPoppedValue, PoppedValue)
105     Операция — ++ExpectedPoppedValue
106     Вызывает Q.Pop()
110 Вызывает TestEqual(TEXT("Test Push and pop - Size"), Q.Count(), ExpectedSize)
111 Вызывает TestEqual(TEXT("Test Push and pop - Capacity"), Q.AllocatedCapacity(), ExpectedCapacity)
112 Вызывает TestTrue (TEXT("Test Push and pop - Expected"), FResizableCircularQueueTestUtil::VerifyQueueIntegrity(Q, ElementPopMod, 1))
117 Объявляет — const ElementT ElementsToPush = 256;
119 Объявляет — FResizableCircularQueueTestUtil::QueueT Q(ElementsToPush);
121 Вызывает TestTrue(TEXT ("Test Push and pop all - IsEmpty before"), Q.IsEmpty())
122 Вызывает TestEqual(TEXT("Test Push and pop all - Size before"), Q.Count(), SIZE_T(0))
124 Цикл — for (ElementT It=0; It < ElementsToPush; ++It)
126   Вызывает Q.Enqueue(It)
129 Вызывает TestEqual(TEXT("Test Push and pop all - Size"), Q.Count(), ElementsToPush)
130 Вызывает TestEqual(TEXT("Test Push and pop all - Capacity"), Q.AllocatedCapacity(), ElementsToPush)
131 Вызывает TestTrue (TEXT("Test Push and pop all - Expected"), FResizableCircularQueueTestUtil::VerifyQueueIntegrity(Q, 0, 1))
133 Цикл — for (ElementT It=0; It < ElementsToPush; ++It)
135   Вызывает Q.Pop()
138 Вызывает TestTrue( TEXT("Test Push and pop all - IsEmpty after"), Q.IsEmpty())
139 Вызывает TestEqual(TEXT("Test Push and pop all - Size after"), Q.Count(), SIZE_T(0))
140 Вызывает TestEqual(TEXT("Test Push and pop all - Capacity after"), Q.AllocatedCapacity(), ElementsToPush)
145 Операция — struct FStructWithDestructorForResizableCiruclarQueuePopTest { ~FStructWithDestructorForResizableCiruclarQueuePopTest() { --Count; check(Count == 0); } int Count = 1; }
156 Операция — using FMyTestQueue = TResizableCircularQueue<FStructWithDestructorForResizableCiruclarQueuePopTest>;
160 Объявляет — FMyTestQueue Q(0);
161 Вызывает Q.Enqueue(FStructWithDestructorForResizableCiruclarQueuePopTest())
162 Вызывает Q.Pop(0)
163 Вызывает TestEqual(TEXT("Pop zero elements leaves one element in the queue."), Q.Count(), SIZE_T(1))
168 Объявляет — FMyTestQueue Q(32);
169 Цикл — for (; Q.Count() < Q.AllocatedCapacity();)
171   Вызывает Q.Enqueue(FStructWithDestructorForResizableCiruclarQueuePopTest())
175 Вызывает Q.Pop(1)
176 Вызывает TestEqual(TEXT("Pop one element leaves queue at capacity minus one."), Q.Count(), Q.AllocatedCapacity() - SIZE_T(1))
178 Вызывает Q.Enqueue(FStructWithDestructorForResizableCiruclarQueuePopTest())
179 Вызывает Q.Pop(Q.Count())
180 Вызывает TestTrue(TEXT("Pop of all elements leaves queue empty."), Q.IsEmpty())
186 Объявляет — const ElementT ElementsToPush = 256;
187 Объявляет — const SIZE_T ElementPopMod = 16;
188 Объявляет — const SIZE_T ExpectedSize = 256 - ElementPopMod;
189 Объявляет — const SIZE_T ExpectedCapacity = 256;
191 Объявляет — FResizableCircularQueueTestUtil::QueueT Q(4);
194 Вызывает FResizableCircularQueueTestUtil::OverideHeadAndTail(Q, uint32(-2), uint32(-2))
196 Вызывает TestTrue(TEXT ("Test index wrap - IsEmpty before"), Q.IsEmpty())
197 Вызывает TestEqual(TEXT("Test index wrap - Size before"), Q.Count(), SIZE_T(0))
199 Цикл — for (ElementT It=0; It < ElementsToPush; ++It)
201   Вызывает Q.Enqueue(It)
204 Вызывает TestEqual(TEXT("Test index wrap - Size"), Q.Count(), ElementsToPush)
205 Вызывает TestEqual(TEXT("Test index wrap - Capacity"), Q.AllocatedCapacity(), ElementsToPush)
206 Вызывает TestTrue (TEXT("Test index wrap - Expected"), FResizableCircularQueueTestUtil::VerifyQueueIntegrity(Q, 0, 1))
208 Цикл — for (ElementT It=0; It < ElementsToPush; ++It)
210   Вызывает Q.Pop()
213 Вызывает TestTrue( TEXT("Test index wrap - IsEmpty after"), Q.IsEmpty())
214 Вызывает TestEqual(TEXT("Test index wrap - Size after"), Q.Count(), SIZE_T(0))
215 Вызывает TestEqual(TEXT("Test index wrap - Capacity after"), Q.AllocatedCapacity(), ElementsToPush)
220 Объявляет — const ElementT ElementsToPush = 9;
221 Объявляет — const SIZE_T ElementsToPop = 5;
222 Объявляет — const SIZE_T ExpectedCapacity = 16;
223 Объявляет — const SIZE_T ExpectedCapacityAfterTrim = 4;
225 Объявляет — FResizableCircularQueueTestUtil::QueueT Q(0);
227 Цикл — for (ElementT It=0; It < ElementsToPush; ++It)
229   Вызывает Q.Enqueue(It)
232 Вызывает TestEqual(TEXT("Test Trim - Size"), Q.Count(), ElementsToPush)
233 Вызывает TestEqual(TEXT("Test Trim - Capacity"), Q.AllocatedCapacity(), ExpectedCapacity)
234 Вызывает TestTrue(TEXT("Test Trim - Expected"), FResizableCircularQueueTestUtil::VerifyQueueIntegrity(Q, 0, 1))
236 Цикл — for (SIZE_T It=0; It < ElementsToPop; ++It)
238   Вызывает Q.Pop()
241 Вызывает Q.Trim()
243 Вызывает TestEqual(TEXT("Test Trim - Size"), Q.Count(), ElementsToPush - ElementsToPop)
244 Вызывает TestEqual(TEXT("Test Trim - Capacity"), Q.AllocatedCapacity(), ExpectedCapacityAfterTrim)
245 Вызывает TestTrue(TEXT("Test Trim - Expected"), FResizableCircularQueueTestUtil::VerifyQueueIntegrity(Q, ElementsToPop, 1))
250 Объявляет — FResizableCircularQueueTestUtil::QueueT Q(0);
252 Вызывает Q.Trim()
254 Вызывает TestEqual(TEXT("Test trim empty - Size"), Q.Count(), SIZE_T(0))
255 Вызывает TestEqual(TEXT("Test trim empty - Capacity"), Q.AllocatedCapacity(), SIZE_T(0))
260 Операция — struct FNonTrivialStruct { FNonTrivialStruct() : Value(10) {} int Value; }
267 Операция — using FQueue = TResizableCircularQueue<TArray<FNonTrivialStruct>>;
270 Объявляет — FQueue Q;
271 Объявляет — FQueue::ElementT& Array = Q.Enqueue();
272 Вызывает TestEqual(TEXT("Test enqueue non-trivial element"), Array.Num(), 0)
276 Объявляет — FQueue Q;
277 Объявляет — FQueue::ElementT Array;
278 Вызывает Array.SetNum(2)
279 Вызывает Q.Enqueue(Array)
281 Объявляет — const FQueue::ElementT& ArrayInQ = Q.Peek();
282 Вызывает TestEqual(TEXT("Test enqueue array with size 2"), ArrayInQ.Num(), 2)
283 Вызывает TestNotEqual(TEXT("Test enqueue array with size 2 has different allocation"), ArrayInQ.GetData(), static_cast<const FQueue::ElementT&>(Array).GetData())
289 Операция — using FQueue = TResizableCircularQueue<int>;
291 Объявляет — FQueue Q(8);
292 Объявляет — int& Value = Q.EnqueueDefaulted_GetRef();
293 Вызывает TestEqual(TEXT("Test enqueue of initialized primitive type"), Value, 0)
296 Вызывает check(!HasAnyErrors())
298 Возвращает true
```

<a id="sym-1486894"></a>

## FResizableCircularQueueTest::RunTest::FStructWithDestructorForResizableCiruclarQueuePopTest::~FStructWithDestructorForResizableCiruclarQueuePopTest

Source/Runtime/Net/Core/Private/Net/Core/Misc/ResizableCircularQueueTests.cpp, строка 147 · function

```
FResizableCircularQueueTest::RunTest::FStructWithDestructorForResizableCiruclarQueuePopTest::~FStructWithDestructorForResizableCiruclarQueuePopTest()
```

AST · строки 147–151

```
149 Операция — --Count
150 Вызывает check(Count == 0)
```

<a id="sym-1486895"></a>

## FResizableCircularQueueTest::RunTest::FNonTrivialStruct::FNonTrivialStruct

Source/Runtime/Net/Core/Private/Net/Core/Misc/ResizableCircularQueueTests.cpp, строка 262 · function

```
FResizableCircularQueueTest::RunTest::FNonTrivialStruct::FNonTrivialStruct()
```

AST · строки 262–262

```
262 Инициализирует — : Value(10)
262 Пустое тело функции.
```

<a id="sym-1486896"></a>

## UE::Net::FNetBitArray::ToString

Source/Runtime/Net/Core/Private/Net/Core/NetBitArray.cpp, строка 15 · function

```
FString UE::Net::FNetBitArray::ToString() const
```

Возвращает результат FNetBitArrayPrinter::PrintSetSummary с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FNetBitArrayPrinter::PrintSetSummary(*this)
```

<a id="sym-1486897"></a>

## UE::Net::FNetBitArrayView::ToString

Source/Runtime/Net/Core/Private/Net/Core/NetBitArray.cpp, строка 23 · function

```
FString UE::Net::FNetBitArrayView::ToString() const
```

Возвращает результат FNetBitArrayPrinter::PrintSetSummary с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FNetBitArrayPrinter::PrintSetSummary(*this)
```

<a id="sym-1486898"></a>

## UE::Net::FNetBitArrayHelper::GetSetBitIndices

Source/Runtime/Net/Core/Private/Net/Core/NetBitArray.cpp, строка 32 · function

```
uint32 UE::Net::FNetBitArrayHelper::GetSetBitIndices(const FNetBitArrayHelper::StorageWordType * Storage,const uint32 BitCount,const uint32 StartIndex,const uint32 Count,uint32 * const OutIndices,const uint32 OutIndicesCapacity)
```

AST · строки 32–63

```
34 Если ((!ensure(OutIndicesCapacity > 0)) | (StartIndex >= BitCount) | (Count == 0))
36   Возвращает 0U
40 Объявляет — const uint32 EndIndex = static_cast<uint32>(FPlatformMath::Min(uint64(StartIndex) + Count - 1U, uint64(BitCount) - 1U));
47 Объявляет — uint32 StoredIndexCount = 0;
48 Цикл — for (uint32 WordIt = StartIndex/WordBitCount, Index = StartIndex & ~(WordBitCount - 1U); (Index <= EndIndex) & (StoredIndexCount < OutIndicesCapacity); Index += WordBitCount, ++WordIt)
50   Объявляет — StorageWordType CurrentWord = Storage[WordIt];
51   Цикл с условием — while ((CurrentWord != 0) & (StoredIndexCount < OutIndicesCapacity))
53     Объявляет — const uint32 LeastSignificantBit = CurrentWord & StorageWordType(-TSignedIntType<sizeof(StorageWordType)>::Type(CurrentWord));
54     Обновляет CurrentWord операцией ^= с LeastSignificantBit
56     Объявляет — const uint32 OutIndex = Index + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
57     Записывает в OutIndices[StoredIndexCount] значение OutIndex
58     Обновляет StoredIndexCount операцией += с (OutIndex >= StartIndex) & (OutIndex <= EndIndex)
62 Возвращает StoredIndexCount
```

<a id="sym-1486899"></a>

## UE::Net::FNetBitArrayHelper::CountSetBits

Source/Runtime/Net/Core/Private/Net/Core/NetBitArray.cpp, строка 65 · function

```
uint32 UE::Net::FNetBitArrayHelper::CountSetBits(const StorageWordType * Storage,const uint32 BitCount,const uint32 StartIndex,const uint32 Count)
```

AST · строки 65–92

```
67 Если ((StartIndex >= BitCount) | (Count == 0))
69   Возвращает 0U
72 Объявляет — const uint32 EndIndex = static_cast<uint32>(FPlatformMath::Min(uint64(StartIndex) + Count - 1U, uint64(BitCount) - 1U));
73 Объявляет — const uint32 WordStartIt = StartIndex/WordBitCount;
74 Объявляет — StorageWordType StartWordMask = (~StorageWordType(0) << (StartIndex & (WordBitCount - 1U)));
75 Объявляет — const uint32 WordEndIt = EndIndex/WordBitCount;
76 Объявляет — const StorageWordType EndWordMask = (~StorageWordType(0) >> (~EndIndex & (WordBitCount - 1U)));
78 Объявляет — StorageWordType SetBitsCount = 0;
80 Цикл — for (uint32 WordIt = WordStartIt; WordIt <= WordEndIt; ++WordIt)
83   Объявляет — const bool bIsEndWord = (WordIt == WordEndIt);
84   Объявляет — const StorageWordType WordMask = StartWordMask & (bIsEndWord ? EndWordMask : ~StorageWordType(0));
86   Записывает в StartWordMask значение ~StorageWordType(0)
88   Обновляет SetBitsCount операцией += с FPlatformMath::CountBits(Storage[WordIt] & WordMask)
91 Возвращает SetBitsCount
```

<a id="sym-1486900"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Core/Private/Net/Core/NetCoreModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogNetFastTArray)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1486901"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Core/Private/Net/Core/NetCoreModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogNetCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1486902"></a>

## FNetCoreModule::StartupModule

Source/Runtime/Net/Core/Private/Net/Core/NetCoreModule.cpp, строка 31 · function

```
void FNetCoreModule::StartupModule()
```

AST · строки 31–35

```
33 Вызывает UE::Net::FNetHandleManager::Init()
34 Вызывает UE::Net::FGlobalDirtyNetObjectTracker::Init()
```

<a id="sym-1486903"></a>

## FNetCoreModule::ShutdownModule

Source/Runtime/Net/Core/Private/Net/Core/NetCoreModule.cpp, строка 37 · function

```
void FNetCoreModule::ShutdownModule()
```

AST · строки 37–41

```
39 Вызывает UE::Net::FGlobalDirtyNetObjectTracker::Deinit()
40 Вызывает UE::Net::FNetHandleManager::Deinit()
```

<a id="sym-1486904"></a>

## FNetCoreModule::SupportsDynamicReloading

Source/Runtime/Net/Core/Private/Net/Core/NetCoreModule.cpp, строка 43 · function

```
bool FNetCoreModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-1486905"></a>

## IMPLEMENT_MODULE

Source/Runtime/Net/Core/Private/Net/Core/NetCoreModule.cpp, строка 50 · prototype

```
IMPLEMENT_MODULE(FNetCoreModule,NetCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1486906"></a>

## UE::Net::FNetHandle::ToString

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandle.cpp, строка 10 · function

```
FString UE::Net::FNetHandle::ToString() const
```

AST · строки 10–15

```
12 Объявляет — TStringBuilder<64> StringBuilder;
13 Операция — StringBuilder << *this
14 Возвращает FString(StringBuilder.ToView())
```

<a id="sym-1486907"></a>

## operator <<

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandle.cpp, строка 19 · function

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,const UE::Net::FNetHandle & NetHandle)
```

Границы Ctags · строки 19–22

```
21 Возвращает Builder.Appendf("NetHandle (Id=%u)", NetHandle.GetId())
```

<a id="sym-1486908"></a>

## operator <<

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandle.cpp, строка 24 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,const UE::Net::FNetHandle & NetHandle)
```

Границы Ctags · строки 24–27

```
26 Возвращает Builder.Appendf(UTF8TEXT("NetHandle (Id=%u)"), NetHandle.GetId())
```

<a id="sym-1486909"></a>

## operator <<

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandle.cpp, строка 29 · function

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,const UE::Net::FNetHandle & NetHandle)
```

Границы Ctags · строки 29–32

```
31 Возвращает Builder.Appendf(WIDETEXT("NetHandle (Id=%u)"), NetHandle.GetId())
```

<a id="sym-1486910"></a>

## UE::Net::FNetHandleManager::FPimpl::CreateNetHandle

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandleManager.cpp, строка 15 · prototype

```
FNetHandle UE::Net::FNetHandleManager::FPimpl::CreateNetHandle(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486917)

<a id="sym-1486911"></a>

## UE::Net::FNetHandleManager::GetNetHandle

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandleManager.cpp, строка 23 · function

```
FNetHandle UE::Net::FNetHandleManager::GetNetHandle(const UObject * Object)
```

AST с фрагментами · строки 23–53

```
25 Если (!Instance)
27   Возвращает FNetHandle()
30 Объявляет — TMap<const UObject*, FNetHandle>::TKeyIterator KeyIt = Instance->ObjectToNetHandle.CreateKeyIterator(Object);
31 Если (KeyIt)
33   Объявляет — FNetHandle Handle = KeyIt.Value();
34   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
35     Если (Handle.Value == FRemoteObjectId(Object))
37       Операция — UObject* ResolvedObject = Handle.Value.ResolveObjectPtrEvenIfUnreachable()
38     Если (ResolvedObject == Object)
41       Возвращает Handle
43     Иначе
46       Вызывает KeyIt.RemoveCurrent()
47       Вызывает Instance->NetHandleToObject.Remove(Handle)
48       Возвращает FNetHandle()
52 Возвращает FNetHandle()
```

<a id="sym-1486912"></a>

## UE::Net::FNetHandleManager::GetOrCreateNetHandle

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandleManager.cpp, строка 55 · function

```
FNetHandle UE::Net::FNetHandleManager::GetOrCreateNetHandle(const UObject * Object)
```

AST с фрагментами · строки 55–92

```
57 Если (!Instance)
59   Возвращает FNetHandle()
62 Объявляет — TMap<const UObject*, FNetHandle>::TKeyIterator KeyIt = Instance->ObjectToNetHandle.CreateKeyIterator(Object);
63 Если (KeyIt)
65   Объявляет — FNetHandle Handle = KeyIt.Value();
66   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
67     Если (Handle.Value == FRemoteObjectId(Object))
69       Операция — UObject* ResolvedObject = Handle.Value.ResolveObjectPtrEvenIfUnreachable()
70     Если (Object == ResolvedObject)
70       Операция — 
73   Возвращает Handle
77   Вызывает KeyIt.RemoveCurrent()
78   Вызывает Instance->NetHandleToObject.Remove(Handle)
83 Объявляет — FNetHandle Handle = Instance->CreateNetHandle(Object);
84 Если (Handle.IsValid())
86   Вызывает Instance->NetHandleToObject.Emplace(Handle, Object)
87   Вызывает Instance->ObjectToNetHandle.Emplace(Object, Handle)
88   Возвращает Handle
91 Возвращает FNetHandle()
```

<a id="sym-1486913"></a>

## UE::Net::FNetHandleManager::MakeNetHandleFromId

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandleManager.cpp, строка 94 · function

```
FNetHandle UE::Net::FNetHandleManager::MakeNetHandleFromId(uint32 Id)
```

AST · строки 94–112

```
97 Если (!Instance)
99   Возвращает FNetHandle()
102 Если (FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(static_cast<int32>(Id)))
104   Объявляет — FNetHandle::FInternalValue InternalValue;
105   Записывает в InternalValue.Id значение Id
106   Записывает в InternalValue.Epoch значение static_cast<uint32>(ObjectItem->GetSerialNumber())
107   Объявляет — FNetHandle Handle(InternalValue);
108   Возвращает Handle
111 Возвращает FNetHandle()
```

<a id="sym-1486914"></a>

## UE::Net::FNetHandleManager::DestroyNetHandle

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandleManager.cpp, строка 114 · function

```
void UE::Net::FNetHandleManager::DestroyNetHandle(FNetHandle Handle)
```

AST · строки 114–126

```
116 Если (!Instance)
118   Завершает вызов без значения
121 Объявляет — const UObject* Object = nullptr;
122 Если (Instance->NetHandleToObject.RemoveAndCopyValue(Handle, Object))
124   Вызывает Instance->ObjectToNetHandle.Remove(Object)
```

<a id="sym-1486915"></a>

## UE::Net::FNetHandleManager::Init

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandleManager.cpp, строка 128 · function

```
void UE::Net::FNetHandleManager::Init()
```

AST · строки 128–132

```
130 Вызывает checkf(Instance == nullptr, TEXT("%s"), TEXT("Only one FNetHandleManager instance may exist."))
131 Записывает в Instance значение new FNetHandleManager::FPimpl()
```

<a id="sym-1486916"></a>

## UE::Net::FNetHandleManager::Deinit

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandleManager.cpp, строка 134 · function

```
void UE::Net::FNetHandleManager::Deinit()
```

AST · строки 134–138

```
136 Операция — delete Instance
137 Записывает в Instance значение nullptr
```

<a id="sym-1486917"></a>

## UE::Net::FNetHandleManager::FPimpl::CreateNetHandle

Source/Runtime/Net/Core/Private/Net/Core/NetHandle/NetHandleManager.cpp, строка 141 · function

```
FNetHandle UE::Net::FNetHandleManager::FPimpl::CreateNetHandle(const UObject * Object) const
```

Границы Ctags · строки 141–150

```
143 Если (!IsValid(Object))
145   Возвращает FNetHandle()
148 Объявляет — FNetHandle Handle = FNetHandle(FObjectKey(Object));
149 Возвращает Handle
```

<a id="sym-1486918"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Core/Private/Net/Core/NetToken/NetTokenExportContext.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogNetToken)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1486919"></a>

## UE::Net::FNetTokenExportScope::FNetTokenExportScope

Source/Runtime/Net/Core/Private/Net/Core/NetToken/NetTokenExportContext.cpp, строка 12 · function

```
UE::Net::FNetTokenExportScope::FNetTokenExportScope(FNetBitWriter & InNetBitWriter,UE::Net::FNetTokenStore * InNetTokenStore,FNetTokenExportContext::FNetTokenExports & TargetExports,const char * InDebugName)
```

AST · строки 12–19

```
13 Инициализирует — : ExportContext(InNetTokenStore, &TargetExports) , NetBitWriter(InNetBitWriter) , OldExportContext(InNetBitWriter.NetTokenExportContext.Get()) , DebugName(InDebugName)
18 Вызывает NetBitWriter.NetTokenExportContext.Set(&ExportContext)
```

<a id="sym-1486920"></a>

## UE::Net::FNetTokenExportScope::~FNetTokenExportScope

Source/Runtime/Net/Core/Private/Net/Core/NetToken/NetTokenExportContext.cpp, строка 21 · function

```
UE::Net::FNetTokenExportScope::~FNetTokenExportScope()
```

AST · строки 21–34

```
24 Вызывает NetBitWriter.NetTokenExportContext.Set(OldExportContext)
26 Если (!ExportContext.NetTokensPendingExport->IsEmpty() && (UE_GET_LOG_VERBOSITY(LogNetToken) >= ELogVerbosity::Verbose))
28   Вызывает UE_LOGF(LogNetToken, Verbose, "FNetTokenExportScope %s added %d pending exports", DebugName, ExportContext.NetTokensPendingExport->Num())
29   Перебор — for (UE::Net::FNetToken NetToken : *ExportContext.NetTokensPendingExport)
31     Вызывает UE_LOGF(LogNetToken, Verbose, "Pending export %ls", *NetToken.ToString())
```

<a id="sym-1486921"></a>

## UE::Net::FNetTokenExportContext::FNetTokenExportContext

Source/Runtime/Net/Core/Private/Net/Core/NetToken/NetTokenExportContext.cpp, строка 36 · function

```
UE::Net::FNetTokenExportContext::FNetTokenExportContext(FNetTokenStore * InNetTokenStore,FNetTokenExports * InNetTokensPendingExport)
```

AST · строки 36–40

```
37 Инициализирует — : NetTokenStore(InNetTokenStore) , NetTokensPendingExport(InNetTokensPendingExport)
39 Пустое тело функции.
```

<a id="sym-1486922"></a>

## UE::Net::FNetTokenExportContext::GetNetTokenExportContext

Source/Runtime/Net/Core/Private/Net/Core/NetToken/NetTokenExportContext.cpp, строка 42 · function

```
FNetTokenExportContext * UE::Net::FNetTokenExportContext::GetNetTokenExportContext(FArchive & Ar)
```

AST · строки 42–52

```
44 Если (Ar.IsSaving() && ensureMsgf(Ar.IsNetArchive(), TEXT("Trying to export net tokens for archive that is not a NetBitWriter")))
47   Объявляет — FNetBitWriter& NetBitWriter = static_cast<FNetBitWriter&>(Ar);
48   Возвращает NetBitWriter.NetTokenExportContext.Get()
51 Возвращает nullptr
```

<a id="sym-1486923"></a>

## UE::Net::FNetTokenExportContext::AppendNetTokensPendingExport

Source/Runtime/Net/Core/Private/Net/Core/NetToken/NetTokenExportContext.cpp, строка 54 · function

```
void UE::Net::FNetTokenExportContext::AppendNetTokensPendingExport(TArrayView<const UE::Net::FNetToken> NetTokens)
```

AST · строки 54–60

```
56 Если (ensure(NetTokensPendingExport))
58   Вызывает NetTokensPendingExport->Append(NetTokens)
```

<a id="sym-1486924"></a>

## UE::Net::FNetTokenExportContext::AddNetTokenPendingExport

Source/Runtime/Net/Core/Private/Net/Core/NetToken/NetTokenExportContext.cpp, строка 62 · function

```
void UE::Net::FNetTokenExportContext::AddNetTokenPendingExport(UE::Net::FNetToken NetToken)
```

AST · строки 62–69

```
64 Если (ensure(NetTokensPendingExport) && NetToken.IsValid())
66   Вызывает NetTokensPendingExport->Add(NetToken)
67   Вызывает UE_LOGF(LogNetToken, Verbose, "FNetTokenExportContext::AddNetTokenPendingExport %ls", *NetToken.ToString())
```

<a id="sym-1486925"></a>

## UE::Net::FNetTokenExportContext::GetNetTokensPendingExport

Source/Runtime/Net/Core/Private/Net/Core/NetToken/NetTokenExportContext.cpp, строка 71 · function

```
TArrayView<const UE::Net::FNetToken> UE::Net::FNetTokenExportContext::GetNetTokensPendingExport() const
```

AST · строки 71–74

```
73 Возвращает NetTokensPendingExport ? MakeArrayView(*NetTokensPendingExport) : MakeArrayView<const UE::Net::FNetToken>(nullptr, 0U)
```

<a id="sym-1486926"></a>

## UE::Net::Private::FNetPropertyConditionManager::FNetPropertyConditionManager

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 18 · function

```
UE::Net::Private::FNetPropertyConditionManager::FNetPropertyConditionManager()
```

AST · строки 18–21

```
20 Записывает в PostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FNetPropertyConditionManager::PostGarbageCollect)
```

<a id="sym-1486927"></a>

## UE::Net::Private::FNetPropertyConditionManager::~FNetPropertyConditionManager

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 23 · function

```
UE::Net::Private::FNetPropertyConditionManager::~FNetPropertyConditionManager()
```

AST · строки 23–26

```
25 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGarbageCollectHandle)
```

<a id="sym-1486928"></a>

## UE::Net::Private::FNetPropertyConditionManager::Get

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 28 · function

```
FNetPropertyConditionManager & UE::Net::Private::FNetPropertyConditionManager::Get()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static FNetPropertyConditionManager Singleton;
31 Возвращает Singleton
```

<a id="sym-1486929"></a>

## UE::Net::Private::FNetPropertyConditionManager::SetPropertyActive

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 34 · function

```
void UE::Net::Private::FNetPropertyConditionManager::SetPropertyActive(const UObject * Object,const uint16 RepIndex,const bool bActive)
```

AST · строки 34–43

```
36 Объявляет — const FObjectKey ObjectKey(Object);
38 Объявляет — TSharedPtr<FRepChangedPropertyTracker> Tracker = FindPropertyTracker(ObjectKey);
39 Если (Tracker.IsValid())
41   Вызывает Tracker->SetCustomIsActiveOverride(Object, RepIndex, bActive)
```

<a id="sym-1486930"></a>

## UE::Net::Private::FNetPropertyConditionManager::SetPropertyActiveOverride

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 45 · function

```
void UE::Net::Private::FNetPropertyConditionManager::SetPropertyActiveOverride(const UObject * Object,const uint16 RepIndex,const bool bActive)
```

AST · строки 45–61

```
47 Объявляет — const FObjectKey ObjectKey(Object);
50 Если (LastFoundTrackerKey != ObjectKey || LastFoundTracker == nullptr)
52   Объявляет — TSharedPtr<FRepChangedPropertyTracker> Tracker = bAllowCreateTrackerFromSetPropertyActiveOverride ? FindOrCreatePropertyTracker(ObjectKey) : FindPropertyTracker(ObjectKey);
53   Записывает в LastFoundTrackerKey значение ObjectKey
54   Записывает в LastFoundTracker значение Tracker.Get()
57 Если (LastFoundTracker)
59   Вызывает LastFoundTracker->SetCustomIsActiveOverride(Object, RepIndex, bActive)
```

<a id="sym-1486931"></a>

## UE::Net::Private::FNetPropertyConditionManager::SetPropertyDynamicCondition

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 63 · function

```
void UE::Net::Private::FNetPropertyConditionManager::SetPropertyDynamicCondition(const UObject * Object,const uint16 RepIndex,const ELifetimeCondition Condition)
```

AST · строки 63–72

```
65 Объявляет — const FObjectKey ObjectKey(Object);
67 Объявляет — TSharedPtr<FRepChangedPropertyTracker> Tracker = FindPropertyTracker(ObjectKey);
68 Если (Tracker.IsValid())
70   Вызывает Tracker->SetDynamicCondition(Object, RepIndex, Condition)
```

<a id="sym-1486932"></a>

## UE::Net::Private::FNetPropertyConditionManager::NotifyObjectDestroyed

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 74 · function

```
void UE::Net::Private::FNetPropertyConditionManager::NotifyObjectDestroyed(const FObjectKey ObjectKey)
```

AST · строки 74–83

```
76 Если (ObjectKey == LastFoundTrackerKey)
78   Записывает в LastFoundTrackerKey значение FObjectKey()
79   Записывает в LastFoundTracker значение nullptr
82 Вызывает PropertyTrackerMap.Remove(ObjectKey)
```

<a id="sym-1486933"></a>

## UE::Net::Private::FNetPropertyConditionManager::FindOrCreatePropertyTracker

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 85 · function

```
TSharedPtr<FRepChangedPropertyTracker> UE::Net::Private::FNetPropertyConditionManager::FindOrCreatePropertyTracker(const FObjectKey ObjectKey)
```

AST · строки 85–112

```
87 Объявляет — TSharedPtr<FRepChangedPropertyTracker> Tracker = FindPropertyTracker(ObjectKey);
88 Если (!Tracker.IsValid())
90   Если (UObject* Obj = ObjectKey.ResolveObjectPtr())
92     Объявляет — UClass* ObjectClass = Obj->GetClass();
93     Вызывает check(ObjectClass)
94     Вызывает ObjectClass->SetUpRuntimeReplicationData()
96     Объявляет — const int32 NumProperties = ObjectClass->ClassReps.Num();
98     Объявляет — FCustomPropertyConditionState ActiveState(NumProperties);
99     Вызывает Obj->GetReplicatedCustomConditionState(ActiveState)
101     Записывает в Tracker значение MakeShared<FRepChangedPropertyTracker>(MoveTemp(ActiveState))
103     Вызывает PropertyTrackerMap.Add(ObjectKey, Tracker)
105   Иначе
107     Вызывает ensureMsgf(false, TEXT("FindOrCreatePropertyTracker: Unable to resolve object key."))
111 Возвращает Tracker
```

<a id="sym-1486934"></a>

## UE::Net::Private::FNetPropertyConditionManager::FindPropertyTracker

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 114 · function

```
TSharedPtr<FRepChangedPropertyTracker> UE::Net::Private::FNetPropertyConditionManager::FindPropertyTracker(const FObjectKey ObjectKey) const
```

Возвращает результат PropertyTrackerMap.FindRef с аргументами ObjectKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает PropertyTrackerMap.FindRef(ObjectKey)
```

<a id="sym-1486935"></a>

## UE::Net::Private::FNetPropertyConditionManager::PostGarbageCollect

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 119 · function

```
void UE::Net::Private::FNetPropertyConditionManager::PostGarbageCollect()
```

AST с фрагментами · строки 119–139

```
121 Вызывает SCOPE_CYCLE_COUNTER(STAT_PropertyConditions_PostGarbageCollect)
123 Цикл — for (auto It = PropertyTrackerMap.CreateIterator(); It; ++It)
125   Если ( #if UE_WITH_REMOTE_OBJECT_HANDLE FObjectPtr(It.Key().GetRemoteId()).GetResidence() == EResidence::Remote || #endif !It.Key().ResolveObjectPtr())
131     Если (It.Key() == LastFoundTrackerKey)
133       Записывает в LastFoundTrackerKey значение FObjectKey()
134       Записывает в LastFoundTracker значение nullptr
136     Вызывает It.RemoveCurrent()
```

<a id="sym-1486936"></a>

## UE::Net::Private::FNetPropertyConditionManager::LogMemory

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/PropertyConditions.cpp, строка 141 · function

```
void UE::Net::Private::FNetPropertyConditionManager::LogMemory(FOutputDevice & Ar)
```

AST · строки 141–158

```
143 Объявляет — FArchiveCountMem CountAr(nullptr);
145 Вызывает PropertyTrackerMap.CountBytes(CountAr)
147 Цикл — for (auto It = PropertyTrackerMap.CreateConstIterator(); It; ++It)
149   Если (It->Value.IsValid())
151     Вызывает It->Value->CountBytes(CountAr)
155 Объявляет — const int32 CountBytes = sizeof(*this) + CountAr.GetNum();
157 Вызывает Ar.Logf(TEXT("  Property Condition Memory: %u"), CountBytes)
```

<a id="sym-1486937"></a>

## FRepChangedPropertyTracker::FRepChangedPropertyTracker

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/RepChangedPropertyTracker.cpp, строка 7 · function

```
FRepChangedPropertyTracker::FRepChangedPropertyTracker(FCustomPropertyConditionState && InActiveState)
```

AST · строки 7–10

```
8 Инициализирует — : ActiveState(MoveTemp(InActiveState))
9 Пустое тело функции.
```

<a id="sym-1486938"></a>

## FRepChangedPropertyTracker::SetCustomIsActiveOverride

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/RepChangedPropertyTracker.cpp, строка 12 · function

```
void FRepChangedPropertyTracker::SetCustomIsActiveOverride(const UObject * OwningObject,const uint16 RepIndex,const bool bIsActive)
```

AST · строки 12–28

```
14 Объявляет — const bool bOldActive = ActiveState.GetActiveState(RepIndex);
15 Вызывает ActiveState.SetActiveState(RepIndex, bIsActive)
17 Ветка препроцессора — #if WITH_PUSH_MODEL
18   Если (!bOldActive && bIsActive)
20     Вызывает MARK_PROPERTY_DIRTY_UNSAFE(OwningObject, RepIndex)
24 Если (bOldActive != bIsActive && UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyCustomConditionChangedDelegate().IsBound())
26   Вызывает UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyCustomConditionChangedDelegate().Broadcast(OwningObject, RepIndex, bIsActive)
```

<a id="sym-1486939"></a>

## FRepChangedPropertyTracker::SetDynamicCondition

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/RepChangedPropertyTracker.cpp, строка 30 · function

```
void FRepChangedPropertyTracker::SetDynamicCondition(const UObject * OwningObject,const uint16 RepIndex,const ELifetimeCondition Condition)
```

AST · строки 30–51

```
32 Объявляет — using namespace UE::Net::Private;
34 Объявляет — const ELifetimeCondition OldCondition = ActiveState.GetDynamicCondition(RepIndex);
35 Если (Condition == OldCondition)
37   Завершает вызов без значения
40 Вызывает ActiveState.SetDynamicCondition(RepIndex, Condition)
42 Ветка препроцессора — #if WITH_PUSH_MODEL
43   Вызывает MARK_PROPERTY_DIRTY_UNSAFE(OwningObject, RepIndex)
46 Объявляет — FPropertyConditionDelegates::FOnPropertyDynamicConditionChanged& Delegate = FPropertyConditionDelegates::GetOnPropertyDynamicConditionChangedDelegate();
47 Если (Delegate.IsBound())
49   Вызывает Delegate.Broadcast(OwningObject, RepIndex, Condition)
```

<a id="sym-1486940"></a>

## FRepChangedPropertyTracker::CountBytes

Source/Runtime/Net/Core/Private/Net/Core/PropertyConditions/RepChangedPropertyTracker.cpp, строка 53 · function

```
void FRepChangedPropertyTracker::CountBytes(FArchive & Ar) const
```

AST · строки 53–58

```
56 Вызывает Ar.CountBytes(sizeof(FRepChangedPropertyTracker), sizeof(FRepChangedPropertyTracker))
57 Вызывает ActiveState.CountBytes(Ar)
```

<a id="sym-1486941"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPushModel,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1486942"></a>

## FNetObjectManagerPushIdHelper::ResetObjectNetPushId

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 22 · function

```
void FNetObjectManagerPushIdHelper::ResetObjectNetPushId(UObject * Object)
```

AST · строки 22–26

```
24 Вызывает check(Object)
25 Вызывает FObjectNetPushIdHelper::SetNetPushIdDynamic(Object, UEPushModelPrivate::FNetPushObjectId().GetValue())
```

<a id="sym-1486943"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::FPushModelObjectManager_CustomId

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 206 · function

```
UEPushModelPrivate::FPushModelObjectManager_CustomId::FPushModelObjectManager_CustomId()
```

AST · строки 206–209

```
208 Записывает в PostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FPushModelObjectManager_CustomId::PostGarbageCollect)
```

<a id="sym-1486944"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::~FPushModelObjectManager_CustomId

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 211 · function

```
UEPushModelPrivate::FPushModelObjectManager_CustomId::~FPushModelObjectManager_CustomId()
```

AST · строки 211–214

```
213 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGarbageCollectHandle)
```

<a id="sym-1486945"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::MarkPropertyDirty

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 216 · function

```
void UEPushModelPrivate::FPushModelObjectManager_CustomId::MarkPropertyDirty(const FNetLegacyPushObjectId ObjectId,const int32 RepIndex)
```

AST · строки 216–224

```
218 Объявляет — const int32 ObjectIndex = ObjectId;
219 Если (LIKELY(PerObjectStates.IsValidIndex(ObjectIndex)))
222   Вызывает PerObjectStates[ObjectIndex].MarkPropertyDirty(static_cast<uint16>(RepIndex))
```

<a id="sym-1486946"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::MarkPropertyDirty

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 226 · function

```
void UEPushModelPrivate::FPushModelObjectManager_CustomId::MarkPropertyDirty(const FNetLegacyPushObjectId ObjectId,const int32 StartRepIndex,const int32 EndRepIndex)
```

AST · строки 226–237

```
228 Объявляет — const int32 ObjectIndex = ObjectId;
229 Если (LIKELY(PerObjectStates.IsValidIndex(ObjectIndex)))
231   Объявляет — FPushModelPerObjectState& ObjectState = PerObjectStates[ObjectIndex];
232   Цикл — for (int32 RepIndex = StartRepIndex; RepIndex <= EndRepIndex; ++RepIndex)
234     Вызывает ObjectState.MarkPropertyDirty(static_cast<uint16>(RepIndex))
```

<a id="sym-1486947"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::AddNetworkObject

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 239 · function

```
const FPushModelPerNetDriverHandle UEPushModelPrivate::FPushModelObjectManager_CustomId::AddNetworkObject(const FObjectKey ObjectKey,const uint16 NumReplicatedProperties)
```

AST · строки 239–253

```
241 Объявляет — FNetLegacyPushObjectId& InternalPushId = ObjectKeyToInternalId.FindOrAdd(ObjectKey, INDEX_NONE);
242 Если (INDEX_NONE == InternalPushId)
244   Записывает в InternalPushId значение PerObjectStates.EmplaceAtLowestFreeIndex(NewObjectLookupPosition, ObjectKey, NumReplicatedProperties)
247 Объявляет — FPushModelPerObjectState& PerObjectState = PerObjectStates[InternalPushId];
248 Вызывает check(PerObjectState.GetNumberOfProperties() == NumReplicatedProperties)
249 Вызывает check(PerObjectState.GetObjectKey() == ObjectKey)
251 Объявляет — const FNetPushPerNetDriverId NetDriverId = PerObjectState.AddPerNetDriverState();
252 Возвращает FPushModelPerNetDriverHandle(NetDriverId, InternalPushId)
```

<a id="sym-1486948"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::RemoveNetworkObject

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 255 · function

```
void UEPushModelPrivate::FPushModelObjectManager_CustomId::RemoveNetworkObject(const FPushModelPerNetDriverHandle Handle)
```

AST · строки 255–263

```
257 Объявляет — const int32 ObjectIndex = Handle.ObjectId;
258 Если (LIKELY(PerObjectStates.IsValidIndex(ObjectIndex)))
260   Объявляет — FPushModelPerObjectState& PerObjectState = PerObjectStates[ObjectIndex];
261   Вызывает PerObjectState.RemovePerNetDriverState(Handle.NetDriverId)
```

<a id="sym-1486949"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::PostGarbageCollect

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 265 · function

```
void UEPushModelPrivate::FPushModelObjectManager_CustomId::PostGarbageCollect()
```

AST · строки 265–299

```
267 Вызывает SCOPE_CYCLE_COUNTER(STAT_PushModel_PostGarbageCollect)
275 Цикл — for (auto It = PerObjectStates.CreateIterator(); It; ++It)
277   Если (!It->HasAnyNetDriverStates())
279     Объявляет — const FObjectKey& ObjectKey = It->GetObjectKey();
281     Если (UObject* DestroyedObj = ObjectKey.ResolveObjectPtrEvenIfUnreachable())
284       Вызывает FNetObjectManagerPushIdHelper::ResetObjectNetPushId(DestroyedObj)
287     Вызывает ObjectKeyToInternalId.Remove(ObjectKey)
288     Вызывает It.RemoveCurrent()
290   Иначе
292     Вызывает It->SetRecentlyCollectedGarbage()
296 Вызывает PerObjectStates.Shrink()
297 Вызывает ObjectKeyToInternalId.Compact()
298 Записывает в NewObjectLookupPosition значение 0
```

<a id="sym-1486950"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::GetPerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 301 · function

```
FPushModelPerNetDriverState * UEPushModelPrivate::FPushModelObjectManager_CustomId::GetPerNetDriverState(const FPushModelPerNetDriverHandle Handle)
```

AST · строки 301–312

```
303 Объявляет — const int32 ObjectIndex = Handle.ObjectId;
304 Если (LIKELY(PerObjectStates.IsValidIndex(ObjectIndex)))
306   Объявляет — FPushModelPerObjectState& ObjectState = PerObjectStates[ObjectIndex];
307   Вызывает ObjectState.PushDirtyStateToNetDrivers()
308   Возвращает &ObjectState.GetPerNetDriverState(Handle.NetDriverId)
311 Возвращает nullptr
```

<a id="sym-1486951"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::DoesHaveDirtyPropertiesOrRecentlyCollectedGarbage

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 314 · function

```
bool UEPushModelPrivate::FPushModelObjectManager_CustomId::DoesHaveDirtyPropertiesOrRecentlyCollectedGarbage(const FPushModelPerNetDriverHandle Handle) const
```

AST · строки 314–325

```
316 Объявляет — const int32 ObjectIndex = Handle.ObjectId;
317 Если (LIKELY(PerObjectStates.IsValidIndex(ObjectIndex)))
319   Объявляет — const FPushModelPerObjectState& ObjectState = PerObjectStates[ObjectIndex];
320   Объявляет — const FPushModelPerNetDriverState& NetDriverState = ObjectState.GetPerNetDriverState(Handle.NetDriverId);
321   Возвращает ObjectState.HasDirtyProperties() || NetDriverState.HasDirtyProperties() || NetDriverState.DidRecentlyCollectGarbage()
324 Возвращает false
```

<a id="sym-1486952"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::ValidateObjectIdReassignment

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 327 · function

```
bool UEPushModelPrivate::FPushModelObjectManager_CustomId::ValidateObjectIdReassignment(FNetLegacyPushObjectId CurrentId,FNetLegacyPushObjectId NewId)
```

AST · строки 327–373

```
329 Если (!PerObjectStates.IsValidIndex(CurrentId))
333   Вызывает UE_LOGF(LogPushModel, Log, "ValidateObjectIdReassignment:  CurrentId is invalid.")
334   Возвращает true
336 Если (!PerObjectStates.IsValidIndex(NewId))
340   Вызывает UE_LOGF(LogPushModel, Fatal, "ValidateObjectIdReassignment: NewId is invalid.")
341   Возвращает false
344 Объявляет — const FPushModelPerObjectState& CurrentObjectState = PerObjectStates[CurrentId];
345 Объявляет — const FPushModelPerObjectState& NewObjectState = PerObjectStates[NewId];
347 Если (CurrentObjectState.GetObjectKey() != NewObjectState.GetObjectKey())
351   Вызывает UE_LOGF(LogPushModel, Log, "ValidateObjectIdReassignment: IDs point to different objects. CurrentObject = %ls, NewObject = %ls", *GetPathNameSafe(CurrentObjectState.GetObjectKey().ResolveObjectPtr()), *GetPathNameSafe(NewObjectState.GetObjectKey().ResolveObjectPtr()))
354   Возвращает true
362 Вызывает UE_LOGF(LogPushModel, Warning, "ValidObjectIdReassignment: IDs point to the same object. Object=%ls", *GetPathNameSafe(CurrentObjectState.GetObjectKey().ResolveObjectPtr()))
365 Вызывает ensureMsgf(false, TEXT("ValidObjectIdReassignment: IDs point to the same object. Object=%s"), *GetPathNameSafe(CurrentObjectState.GetObjectKey().ResolveObjectPtr()))
369 Вызывает PerObjectStates.RemoveAt(NewId)
370 Записывает в NewObjectLookupPosition значение NewId
372 Возвращает false
```

<a id="sym-1486953"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::CountBytes

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 375 · function

```
uint32 UEPushModelPrivate::FPushModelObjectManager_CustomId::CountBytes() const
```

AST · строки 375–388

```
377 Объявляет — FArchiveCountPushModelMem Ar;
379 Вызывает ObjectKeyToInternalId.CountBytes(Ar)
380 Вызывает PerObjectStates.CountBytes(Ar)
382 Цикл — for (TSparseArray<FPushModelPerObjectState>::TConstIterator It = PerObjectStates.CreateConstIterator(); It; ++It)
384   Вызывает It->CountBytes(Ar)
387 Возвращает sizeof(*this) + Ar.GetMem()
```

<a id="sym-1486954"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::HasHandlesAssigned

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 390 · function

```
bool UEPushModelPrivate::FPushModelObjectManager_CustomId::HasHandlesAssigned() const
```

AST · строки 390–393

```
392 Возвращает !ObjectKeyToInternalId.IsEmpty()
```

<a id="sym-1486955"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::PrintAssignedHandles

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 395 · function

```
void UEPushModelPrivate::FPushModelObjectManager_CustomId::PrintAssignedHandles() const
```

AST · строки 395–407

```
397 Вызывает UE_LOGF(LogPushModel, Display, "Starting print of %u objects currently assigned a PushModel handle", ObjectKeyToInternalId.Num())
398 Цикл — for (auto It=ObjectKeyToInternalId.CreateConstIterator(); It; ++It)
400   Объявляет — const FObjectKey& Key = It.Key();
401   Объявляет — const FNetLegacyPushObjectId& Value = It.Value();
403   Объявляет — UObject* ObjPtr = Key.ResolveObjectPtrEvenIfUnreachable();
405   Вызывает UE_LOGF(LogPushModel, Display, "Object: %ls (%ls) | PushObjectId: 0x%x", *GetNameSafe(ObjPtr), IsValid(ObjPtr)?TEXT("Valid"):TEXT("Invalid"), Value)
```

<a id="sym-1486956"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::FArchiveCountPushModelMem::FArchiveCountPushModelMem

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 418 · function

```
UEPushModelPrivate::FPushModelObjectManager_CustomId::FArchiveCountPushModelMem::FArchiveCountPushModelMem()
```

AST · строки 418–421

```
418 Инициализирует — : Mem(0)
420 Записывает в ArIsCountingMemory значение true
```

<a id="sym-1486957"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::FArchiveCountPushModelMem::CountBytes

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 423 · function

```
void UEPushModelPrivate::FPushModelObjectManager_CustomId::FArchiveCountPushModelMem::CountBytes(SIZE_T InNum,SIZE_T InMax)
```

AST · строки 423–423

```
423 Обновляет Mem операцией += с InMax
```

<a id="sym-1486958"></a>

## UEPushModelPrivate::FPushModelObjectManager_CustomId::FArchiveCountPushModelMem::GetMem

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 425 · function

```
SIZE_T UEPushModelPrivate::FPushModelObjectManager_CustomId::FArchiveCountPushModelMem::GetMem() const
```

AST · строки 425–425

```
425 Возвращает Mem
```

<a id="sym-1486959"></a>

## UEPushModelPrivate::__anon0ed82c800102

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 451 · function

```
UEPushModelPrivate::__anon0ed82c800102()
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — []
451 Вызывает PushObjectManager.PrintAssignedHandles()
```

<a id="sym-1486960"></a>

## UEPushModelPrivate::SetIrisMarkPropertyDirtyDelegate

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 457 · function

```
void UEPushModelPrivate::SetIrisMarkPropertyDirtyDelegate(const FIrisMarkPropertyDirty & Delegate)
```

Выполняет присваивание IrisMarkPropertyDirtyDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 457–460

```
459 Записывает в IrisMarkPropertyDirtyDelegate значение Delegate
```

<a id="sym-1486961"></a>

## UEPushModelPrivate::SetIrisMarkPropertiesDirtyDelegate

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 462 · function

```
void UEPushModelPrivate::SetIrisMarkPropertiesDirtyDelegate(const FIrisMarkPropertiesDirty & Delegate)
```

Выполняет присваивание IrisMarkPropertiesDirtyDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 462–465

```
464 Записывает в IrisMarkPropertiesDirtyDelegate значение Delegate
```

<a id="sym-1486962"></a>

## UEPushModelPrivate::MarkPropertyDirty

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 467 · function

```
void UEPushModelPrivate::MarkPropertyDirty(const UObject * Object,const FNetPushObjectId ObjectId,const int32 RepIndex)
```

AST · строки 467–478

```
469 Если (ObjectId.IsIrisId())
472   Вызывает IrisMarkPropertyDirtyDelegate.Execute(Object, ObjectId.GetIrisPushObjectId(), RepIndex)
474 Иначе
476   Вызывает PushObjectManager.MarkPropertyDirty(ObjectId.GetLegacyPushObjectId(), RepIndex)
```

<a id="sym-1486963"></a>

## UEPushModelPrivate::MarkPropertyDirty

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 480 · function

```
void UEPushModelPrivate::MarkPropertyDirty(const UObject * Object,const FNetPushObjectId ObjectId,const int32 StartRepIndex,const int32 EndRepIndex)
```

AST · строки 480–490

```
482 Если (ObjectId.IsIrisId())
484   Вызывает IrisMarkPropertiesDirtyDelegate.Execute(Object, ObjectId.GetIrisPushObjectId(), StartRepIndex, EndRepIndex)
486 Иначе
488   Вызывает PushObjectManager.MarkPropertyDirty(ObjectId.GetLegacyPushObjectId(), StartRepIndex, EndRepIndex)
```

<a id="sym-1486964"></a>

## UEPushModelPrivate::AddPushModelObject

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 504 · function

```
const FPushModelPerNetDriverHandle UEPushModelPrivate::AddPushModelObject(const FObjectKey ObjectId,const uint16 NumberOfReplicatedProperties)
```

Возвращает результат PushObjectManager.AddNetworkObject с аргументами ObjectId, NumberOfReplicatedProperties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает PushObjectManager.AddNetworkObject(ObjectId, NumberOfReplicatedProperties)
```

<a id="sym-1486965"></a>

## UEPushModelPrivate::RemovePushModelObject

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 518 · function

```
void UEPushModelPrivate::RemovePushModelObject(const FPushModelPerNetDriverHandle Handle)
```

Передаёт управление PushObjectManager.RemoveNetworkObject с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает PushObjectManager.RemoveNetworkObject(Handle)
```

<a id="sym-1486966"></a>

## UEPushModelPrivate::GetPerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 529 · function

```
FPushModelPerNetDriverState * UEPushModelPrivate::GetPerNetDriverState(const FPushModelPerNetDriverHandle Handle)
```

Возвращает результат PushObjectManager.GetPerNetDriverState с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает PushObjectManager.GetPerNetDriverState(Handle)
```

<a id="sym-1486967"></a>

## UEPushModelPrivate::DoesHaveDirtyPropertiesOrRecentlyCollectedGarbage

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 537 · function

```
bool UEPushModelPrivate::DoesHaveDirtyPropertiesOrRecentlyCollectedGarbage(const FPushModelPerNetDriverHandle Handle)
```

Возвращает результат PushObjectManager.DoesHaveDirtyPropertiesOrRecentlyCollectedGarbage с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает PushObjectManager.DoesHaveDirtyPropertiesOrRecentlyCollectedGarbage(Handle)
```

<a id="sym-1486968"></a>

## UEPushModelPrivate::ValidateObjectIdReassignment

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 542 · function

```
bool UEPushModelPrivate::ValidateObjectIdReassignment(FNetLegacyPushObjectId CurrentId,FNetLegacyPushObjectId NewId)
```

Возвращает результат PushObjectManager.ValidateObjectIdReassignment с аргументами CurrentId, NewId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает PushObjectManager.ValidateObjectIdReassignment(CurrentId, NewId)
```

<a id="sym-1486969"></a>

## UEPushModelPrivate::LogMemory

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 547 · function

```
void UEPushModelPrivate::LogMemory(FOutputDevice & Ar)
```

AST · строки 547–552

```
549 Объявляет — uint32 Count = PushObjectManager.CountBytes();
551 Вызывает Ar.Logf(TEXT("  Push Model Memory: %u"), Count)
```

<a id="sym-1486970"></a>

## UEPushModelPrivate::IsHandleCreationAllowed

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 555 · function

```
bool UEPushModelPrivate::IsHandleCreationAllowed()
```

AST · строки 555–558

```
557 Возвращает bAllowHandleCreation
```

<a id="sym-1486971"></a>

## UEPushModelPrivate::SetHandleCreationAllowed

Source/Runtime/Net/Core/Private/Net/Core/PushModel/PushModel.cpp, строка 560 · function

```
void UEPushModelPrivate::SetHandleCreationAllowed(bool bAllow)
```

AST · строки 560–570

```
562 Вызывает UE_LOGF(LogPushModel, Log, "PushModel HandleCreation is now %ls", bAllow ? TEXT("enabled") : TEXT("disabled"))
563 Записывает в bAllowHandleCreation значение bAllow
565 Если (!bAllow && PushObjectManager.HasHandlesAssigned())
567   Вызывает PushObjectManager.PrintAssignedHandles()
568   Вызывает ensureMsgf(!PushObjectManager.HasHandlesAssigned(), TEXT("PushModel Handle creation is disabled but there are already handles allocated. See logs for details on the assigned handles"))
```

<a id="sym-1486972"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::FPushModelPerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 19 · function

```
UEPushModelPrivate::FPushModelPerNetDriverState::FPushModelPerNetDriverState(const uint16 InNumberOfProperties)
```

AST · строки 19–24

```
20 Инициализирует — : PropertyDirtyStates(true, InNumberOfProperties) , bRecentlyCollectedGarbage(false) , bHasDirtyProperties(true)
23 Пустое тело функции.
```

<a id="sym-1486973"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::FPushModelPerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 26 · function

```
UEPushModelPrivate::FPushModelPerNetDriverState::FPushModelPerNetDriverState(FPushModelPerNetDriverState && Other)
```

AST · строки 26–30

```
27 Инициализирует — : PropertyDirtyStates(MoveTemp(Other.PropertyDirtyStates)) , bRecentlyCollectedGarbage(Other.bRecentlyCollectedGarbage)
29 Пустое тело функции.
```

<a id="sym-1486974"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::FPushModelPerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 32 · prototype

```
UEPushModelPrivate::FPushModelPerNetDriverState::FPushModelPerNetDriverState(const FPushModelPerNetDriverState & Other)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1486975"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::operator =

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 33 · prototype

```
FPushModelPerNetDriverState & UEPushModelPrivate::FPushModelPerNetDriverState::operator =(const FPushModelPerNetDriverState & Other)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1486976"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::SetRecentlyCollectedGarbage

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 35 · function

```
void UEPushModelPrivate::FPushModelPerNetDriverState::SetRecentlyCollectedGarbage()
```

Выполняет присваивание bRecentlyCollectedGarbage из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в bRecentlyCollectedGarbage значение true
```

<a id="sym-1486977"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::ResetDirtyStates

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 40 · function

```
void UEPushModelPrivate::FPushModelPerNetDriverState::ResetDirtyStates()
```

AST · строки 40–45

```
42 Вызывает ResetBitArray(PropertyDirtyStates)
43 Записывает в bRecentlyCollectedGarbage значение false
44 Записывает в bHasDirtyProperties значение false
```

<a id="sym-1486978"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::CountBytes

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 47 · function

```
void UEPushModelPrivate::FPushModelPerNetDriverState::CountBytes(FArchive & Ar) const
```

Передаёт управление PropertyDirtyStates.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает PropertyDirtyStates.CountBytes(Ar)
```

<a id="sym-1486979"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::IsPropertyDirty

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 52 · function

```
bool UEPushModelPrivate::FPushModelPerNetDriverState::IsPropertyDirty(const uint16 RepIndex) const
```

Возвращает результат индексирования PropertyDirtyStates значением RepIndex. Проверка допустимости индекса внутри оператора [] зависит от типа PropertyDirtyStates.

AST · строки 52–55

```
54 Возвращает PropertyDirtyStates[RepIndex]
```

<a id="sym-1486980"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::GetDirtyProperties

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 57 · function

```
TConstSetBitIterator<> UEPushModelPrivate::FPushModelPerNetDriverState::GetDirtyProperties() const
```

AST · строки 57–60

```
59 Возвращает TConstSetBitIterator<>(PropertyDirtyStates)
```

<a id="sym-1486981"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::DidRecentlyCollectGarbage

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 62 · function

```
bool UEPushModelPrivate::FPushModelPerNetDriverState::DidRecentlyCollectGarbage() const
```

AST · строки 62–65

```
64 Возвращает bRecentlyCollectedGarbage
```

<a id="sym-1486982"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::MarkPropertiesDirty

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 67 · function

```
void UEPushModelPrivate::FPushModelPerNetDriverState::MarkPropertiesDirty(const TBitArray<> & OtherBitArray)
```

AST · строки 67–71

```
69 Вызывает BitwiseOrBitArrays(OtherBitArray, PropertyDirtyStates)
70 Записывает в bHasDirtyProperties значение true
```

<a id="sym-1486983"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::MarkPropertyDirty

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 73 · function

```
void UEPushModelPrivate::FPushModelPerNetDriverState::MarkPropertyDirty(const uint16 RepIndex)
```

AST · строки 73–77

```
75 Записывает в PropertyDirtyStates[RepIndex] значение true
76 Записывает в bHasDirtyProperties значение true
```

<a id="sym-1486984"></a>

## UEPushModelPrivate::FPushModelPerNetDriverState::HasDirtyProperties

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerNetDriverState.h, строка 79 · function

```
bool UEPushModelPrivate::FPushModelPerNetDriverState::HasDirtyProperties() const
```

AST · строки 79–82

```
81 Возвращает bHasDirtyProperties
```

<a id="sym-1486985"></a>

## UEPushModelPrivate::FPushModelPerObjectState::FPushModelPerObjectState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 32 · function

```
UEPushModelPrivate::FPushModelPerObjectState::FPushModelPerObjectState(const FObjectKey InObjectKey,const uint16 InNumberOfProperties)
```

AST · строки 32–37

```
33 Инициализирует — : ObjectKey(InObjectKey) , DirtiedThisFrame(true, InNumberOfProperties) , bHasDirtyProperties(true)
36 Пустое тело функции.
```

<a id="sym-1486986"></a>

## UEPushModelPrivate::FPushModelPerObjectState::FPushModelPerObjectState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 39 · function

```
UEPushModelPrivate::FPushModelPerObjectState::FPushModelPerObjectState(FPushModelPerObjectState && Other)
```

AST · строки 39–46

```
40 Инициализирует — : ObjectKey(Other.ObjectKey) , DirtiedThisFrame(MoveTemp(Other.DirtiedThisFrame)) , PerNetDriverStates(MoveTemp(Other.PerNetDriverStates)) , bHasDirtyProperties(Other.bHasDirtyProperties)
45 Записывает в Other.bHasDirtyProperties значение false
```

<a id="sym-1486987"></a>

## UEPushModelPrivate::FPushModelPerObjectState::FPushModelPerObjectState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 48 · prototype

```
UEPushModelPrivate::FPushModelPerObjectState::FPushModelPerObjectState(const FPushModelPerObjectState & Other)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1486988"></a>

## UEPushModelPrivate::FPushModelPerObjectState::operator =

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 49 · prototype

```
FPushModelPerObjectState & UEPushModelPrivate::FPushModelPerObjectState::operator =(const FPushModelPerObjectState & Other)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1486989"></a>

## UEPushModelPrivate::FPushModelPerObjectState::SetRecentlyCollectedGarbage

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 56 · function

```
void UEPushModelPrivate::FPushModelPerObjectState::SetRecentlyCollectedGarbage()
```

AST · строки 56–62

```
58 Перебор — for (FPushModelPerNetDriverState& NetDriverObject : PerNetDriverStates)
60   Вызывает NetDriverObject.SetRecentlyCollectedGarbage()
```

<a id="sym-1486990"></a>

## UEPushModelPrivate::FPushModelPerObjectState::MarkPropertyDirty

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 64 · function

```
void UEPushModelPrivate::FPushModelPerObjectState::MarkPropertyDirty(const uint16 RepIndex)
```

AST · строки 64–68

```
66 Записывает в DirtiedThisFrame[RepIndex] значение true
67 Записывает в bHasDirtyProperties значение true
```

<a id="sym-1486991"></a>

## UEPushModelPrivate::FPushModelPerObjectState::PushDirtyStateToNetDrivers

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 74 · function

```
void UEPushModelPrivate::FPushModelPerObjectState::PushDirtyStateToNetDrivers()
```

AST · строки 74–86

```
76 Если (bHasDirtyProperties)
78   Перебор — for (FPushModelPerNetDriverState& NetDriverObject : PerNetDriverStates)
80     Вызывает NetDriverObject.MarkPropertiesDirty(DirtiedThisFrame)
83   Вызывает ResetBitArray(DirtiedThisFrame)
84   Записывает в bHasDirtyProperties значение false
```

<a id="sym-1486992"></a>

## UEPushModelPrivate::FPushModelPerObjectState::GetPerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 88 · function

```
FPushModelPerNetDriverState & UEPushModelPrivate::FPushModelPerObjectState::GetPerNetDriverState(FNetPushPerNetDriverId DriverId)
```

Возвращает результат индексирования PerNetDriverStates значением DriverId. Проверка допустимости индекса внутри оператора [] зависит от типа PerNetDriverStates.

Границы Ctags · строки 88–91

```
90 Возвращает PerNetDriverStates[DriverId]
```

<a id="sym-1486993"></a>

## UEPushModelPrivate::FPushModelPerObjectState::GetPerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 93 · function

```
const FPushModelPerNetDriverState & UEPushModelPrivate::FPushModelPerObjectState::GetPerNetDriverState(FNetPushPerNetDriverId DriverId) const
```

Возвращает результат индексирования PerNetDriverStates значением DriverId. Проверка допустимости индекса внутри оператора [] зависит от типа PerNetDriverStates.

Границы Ctags · строки 93–96

```
95 Возвращает PerNetDriverStates[DriverId]
```

<a id="sym-1486994"></a>

## UEPushModelPrivate::FPushModelPerObjectState::AddPerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 98 · function

```
FNetPushPerNetDriverId UEPushModelPrivate::FPushModelPerObjectState::AddPerNetDriverState()
```

AST · строки 98–104

```
100 Объявляет — FSparseArrayAllocationInfo AllocationInfo = PerNetDriverStates.AddUninitialized();
101 Операция — new (AllocationInfo.Pointer) FPushModelPerNetDriverState(static_cast<uint16>(DirtiedThisFrame.Num()))
103 Возвращает AllocationInfo.Index
```

<a id="sym-1486995"></a>

## UEPushModelPrivate::FPushModelPerObjectState::RemovePerNetDriverState

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 106 · function

```
void UEPushModelPrivate::FPushModelPerObjectState::RemovePerNetDriverState(const FNetPushPerNetDriverId DriverId)
```

Передаёт управление PerNetDriverStates.RemoveAt с аргументами DriverId. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает PerNetDriverStates.RemoveAt(DriverId)
```

<a id="sym-1486996"></a>

## UEPushModelPrivate::FPushModelPerObjectState::HasAnyNetDriverStates

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 111 · function

```
const bool UEPushModelPrivate::FPushModelPerObjectState::HasAnyNetDriverStates()
```

AST · строки 111–114

```
113 Возвращает PerNetDriverStates.Num() != 0
```

<a id="sym-1486997"></a>

## UEPushModelPrivate::FPushModelPerObjectState::CountBytes

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 116 · function

```
void UEPushModelPrivate::FPushModelPerObjectState::CountBytes(FArchive & Ar) const
```

AST · строки 116–124

```
118 Вызывает DirtiedThisFrame.CountBytes(Ar)
119 Вызывает PerNetDriverStates.CountBytes(Ar)
120 Перебор — for (const FPushModelPerNetDriverState& PerNetDriverState : PerNetDriverStates)
122   Вызывает PerNetDriverState.CountBytes(Ar)
```

<a id="sym-1486998"></a>

## UEPushModelPrivate::FPushModelPerObjectState::GetNumberOfProperties

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 126 · function

```
const int32 UEPushModelPrivate::FPushModelPerObjectState::GetNumberOfProperties() const
```

Возвращает результат DirtiedThisFrame.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает DirtiedThisFrame.Num()
```

<a id="sym-1486999"></a>

## UEPushModelPrivate::FPushModelPerObjectState::GetObjectKey

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 131 · function

```
const FObjectKey & UEPushModelPrivate::FPushModelPerObjectState::GetObjectKey() const
```

Границы Ctags · строки 131–134

```
133 Возвращает ObjectKey
```

<a id="sym-1487000"></a>

## UEPushModelPrivate::FPushModelPerObjectState::HasDirtyProperties

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelPerObjectState.h, строка 136 · function

```
bool UEPushModelPrivate::FPushModelPerObjectState::HasDirtyProperties() const
```

AST · строки 136–139

```
138 Возвращает bHasDirtyProperties
```

