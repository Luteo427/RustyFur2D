# Записи 2089001–2090000

[По модулям](README.md) · [Предыдущий том](symbols-2089.md) · [Следующий том](symbols-2091.md)

<a id="sym-2089001"></a>

## nsvg__pushAttr

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 860 · function

```
void nsvg__pushAttr(NSVGparser * p)
```

AST · строки 860–866

```
862 Если (p->attrHead < NSVG_MAX_ATTR - 1)
863   Операция — p->attrHead++
864   Вызывает memcpy(&p->attr[p->attrHead], &p->attr[p->attrHead - 1], sizeof(NSVGattrib))
```

<a id="sym-2089002"></a>

## nsvg__popAttr

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 868 · function

```
void nsvg__popAttr(NSVGparser * p)
```

AST · строки 868–872

```
870 Если (p->attrHead > 0)
871   Операция — p->attrHead--
```

<a id="sym-2089003"></a>

## nsvg__actualOrigX

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 874 · function

```
float nsvg__actualOrigX(NSVGparser * p)
```

AST · строки 874–877

```
876 Возвращает p->viewMinx
```

<a id="sym-2089004"></a>

## nsvg__actualOrigY

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 879 · function

```
float nsvg__actualOrigY(NSVGparser * p)
```

AST · строки 879–882

```
881 Возвращает p->viewMiny
```

<a id="sym-2089005"></a>

## nsvg__actualWidth

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 884 · function

```
float nsvg__actualWidth(NSVGparser * p)
```

AST · строки 884–887

```
886 Возвращает p->viewWidth
```

<a id="sym-2089006"></a>

## nsvg__actualHeight

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 889 · function

```
float nsvg__actualHeight(NSVGparser * p)
```

AST · строки 889–892

```
891 Возвращает p->viewHeight
```

<a id="sym-2089007"></a>

## nsvg__actualLength

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 894 · function

```
float nsvg__actualLength(NSVGparser * p)
```

AST · строки 894–898

```
896 Объявляет — float w = nsvg__actualWidth(p), h = nsvg__actualHeight(p);
897 Возвращает sqrtf(w * w + h * h) / sqrtf(2.0f)
```

<a id="sym-2089008"></a>

## nsvg__convertToPixels

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 900 · function

```
float nsvg__convertToPixels(NSVGparser * p,NSVGcoordinate c,float orig,float length)
```

AST · строки 900–917

```
902 Объявляет — NSVGattrib* attr = nsvg__getAttr(p);
903 Выбор ветви — switch (c.units)
904   Ветка NSVG_UNITS_USER
904     Возвращает c.value
905   Ветка NSVG_UNITS_PX
905     Возвращает c.value
906   Ветка NSVG_UNITS_PT
906     Возвращает c.value / 72.0f * p->dpi
907   Ветка NSVG_UNITS_PC
907     Возвращает c.value / 6.0f * p->dpi
908   Ветка NSVG_UNITS_MM
908     Возвращает c.value / 25.4f * p->dpi
909   Ветка NSVG_UNITS_CM
909     Возвращает c.value / 2.54f * p->dpi
910   Ветка NSVG_UNITS_IN
910     Возвращает c.value * p->dpi
911   Ветка NSVG_UNITS_EM
911     Возвращает c.value * attr->fontSize
912   Ветка NSVG_UNITS_EX
912     Возвращает c.value * attr->fontSize * 0.52f
913   Ветка NSVG_UNITS_PERCENT
913     Возвращает orig + c.value / 100.0f * length
914   Ветка default
914     Возвращает c.value
916 Возвращает c.value
```

<a id="sym-2089009"></a>

## nsvg__findGradientData

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 919 · function

```
NSVGgradientData * nsvg__findGradientData(NSVGparser * p,const char * id)
```

AST · строки 919–928

```
921 Объявляет — NSVGgradientData* grad = p->gradients;
922 Цикл с условием — while (grad)
923   Если (strcmp(grad->id, id) == 0)
924     Возвращает grad
925   Записывает в grad значение grad->next
927 Возвращает NULL
```

<a id="sym-2089010"></a>

## nsvg__createGradient

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 930 · function

```
NSVGgradient * nsvg__createGradient(NSVGparser * p,const char * id,const float * localBounds,char * paintType)
```

AST · строки 930–1011

```
932 Объявляет — NSVGattrib* attr = nsvg__getAttr(p);
933 Объявляет — NSVGgradientData* data = NULL;
934 Объявляет — NSVGgradientData* ref = NULL;
935 Объявляет — NSVGgradientStop* stops = NULL;
936 Объявляет — NSVGgradient* grad = NULL;
937 Объявляет — float ox, oy, sw, sh, sl;
938 Объявляет — int nstops = 0;
940 Записывает в data значение nsvg__findGradientData(p, id)
941 Если (data == NULL)
941   Возвращает NULL
944 Записывает в ref значение data
945 Цикл с условием — while (ref != NULL)
946   Если (stops == NULL && ref->stops != NULL)
947     Записывает в stops значение ref->stops
948     Записывает в nstops значение ref->nstops
949     Выходит из ближайшего цикла или switch — break;
951   Записывает в ref значение nsvg__findGradientData(p, ref->ref)
953 Если (stops == NULL)
953   Возвращает NULL
955 Записывает в grad значение (NSVGgradient*)malloc(sizeof(NSVGgradient) + sizeof(NSVGgradientStop) * (nstops - 1))
956 Если (grad == NULL)
956   Возвращает NULL
959 Если (data->units == NSVG_OBJECT_SPACE)
960   Записывает в ox значение localBounds[0]
961   Записывает в oy значение localBounds[1]
962   Записывает в sw значение localBounds[2] - localBounds[0]
963   Записывает в sh значение localBounds[3] - localBounds[1]
965 Иначе
966   Записывает в ox значение nsvg__actualOrigX(p)
967   Записывает в oy значение nsvg__actualOrigY(p)
968   Записывает в sw значение nsvg__actualWidth(p)
969   Записывает в sh значение nsvg__actualHeight(p)
971 Записывает в sl значение sqrtf(sw * sw + sh * sh) / sqrtf(2.0f)
973 Если (data->type == NSVG_PAINT_LINEAR_GRADIENT)
974   Объявляет — float x1, y1, x2, y2, dx, dy;
975   Записывает в x1 значение nsvg__convertToPixels(p, data->linear.x1, ox, sw)
976   Записывает в y1 значение nsvg__convertToPixels(p, data->linear.y1, oy, sh)
977   Записывает в x2 значение nsvg__convertToPixels(p, data->linear.x2, ox, sw)
978   Записывает в y2 значение nsvg__convertToPixels(p, data->linear.y2, oy, sh)
980   Записывает в dx значение x2 - x1
981   Записывает в dy значение y2 - y1
982   Записывает в grad->xform[0] значение dy
982   Записывает в grad->xform[1] значение -dx
983   Записывает в grad->xform[2] значение dx
983   Записывает в grad->xform[3] значение dy
984   Записывает в grad->xform[4] значение x1
984   Записывает в grad->xform[5] значение y1
986 Иначе
987   Объявляет — float cx, cy, fx, fy, r;
988   Записывает в cx значение nsvg__convertToPixels(p, data->radial.cx, ox, sw)
989   Записывает в cy значение nsvg__convertToPixels(p, data->radial.cy, oy, sh)
990   Записывает в fx значение nsvg__convertToPixels(p, data->radial.fx, ox, sw)
991   Записывает в fy значение nsvg__convertToPixels(p, data->radial.fy, oy, sh)
992   Записывает в r значение nsvg__convertToPixels(p, data->radial.r, 0, sl)
994   Записывает в grad->xform[0] значение r
994   Записывает в grad->xform[1] значение 0
995   Записывает в grad->xform[2] значение 0
995   Записывает в grad->xform[3] значение r
996   Записывает в grad->xform[4] значение cx
996   Записывает в grad->xform[5] значение cy
997   Записывает в grad->fx значение fx / r
998   Записывает в grad->fy значение fy / r
1001 Вызывает nsvg__xformMultiply(grad->xform, data->xform)
1002 Вызывает nsvg__xformMultiply(grad->xform, attr->xform)
1004 Записывает в grad->spread значение data->spread
1005 Вызывает memcpy(grad->stops, stops, nstops * sizeof(NSVGgradientStop))
1006 Записывает в grad->nstops значение nstops
1008 Записывает в *paintType значение data->type
1010 Возвращает grad
```

<a id="sym-2089011"></a>

## nsvg__getAverageScale

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1013 · function

```
float nsvg__getAverageScale(float * t)
```

AST · строки 1013–1018

```
1015 Объявляет — float sx = sqrtf(t[0] * t[0] + t[2] * t[2]);
1016 Объявляет — float sy = sqrtf(t[1] * t[1] + t[3] * t[3]);
1017 Возвращает (sx + sy) * 0.5f
```

<a id="sym-2089012"></a>

## nsvg__getLocalBounds

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1020 · function

```
void nsvg__getLocalBounds(float * bounds,NSVGshape * shape,float * xform)
```

AST · строки 1020–1049

```
1022 Объявляет — NSVGpath* path;
1023 Объявляет — float curve[4 * 2], curveBounds[4];
1024 Объявляет — int i, first = 1;
1025 Цикл — for (path = shape->paths; path != NULL; path = path->next)
1026   Вызывает nsvg__xformPoint(&curve[0], &curve[1], path->pts[0], path->pts[1], xform)
1027   Цикл — for (i = 0; i < path->npts - 1; i += 3)
1028     Вызывает nsvg__xformPoint(&curve[2], &curve[3], path->pts[(i + 1) * 2], path->pts[(i + 1) * 2 + 1], xform)
1029     Вызывает nsvg__xformPoint(&curve[4], &curve[5], path->pts[(i + 2) * 2], path->pts[(i + 2) * 2 + 1], xform)
1030     Вызывает nsvg__xformPoint(&curve[6], &curve[7], path->pts[(i + 3) * 2], path->pts[(i + 3) * 2 + 1], xform)
1031     Вызывает nsvg__curveBounds(curveBounds, curve)
1032     Если (first)
1033       Записывает в bounds[0] значение curveBounds[0]
1034       Записывает в bounds[1] значение curveBounds[1]
1035       Записывает в bounds[2] значение curveBounds[2]
1036       Записывает в bounds[3] значение curveBounds[3]
1037       Записывает в first значение 0
1039     Иначе
1040       Записывает в bounds[0] значение nsvg__minf(bounds[0], curveBounds[0])
1041       Записывает в bounds[1] значение nsvg__minf(bounds[1], curveBounds[1])
1042       Записывает в bounds[2] значение nsvg__maxf(bounds[2], curveBounds[2])
1043       Записывает в bounds[3] значение nsvg__maxf(bounds[3], curveBounds[3])
1045     Записывает в curve[0] значение curve[6]
1046     Записывает в curve[1] значение curve[7]
```

<a id="sym-2089013"></a>

## nsvg__addShape

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1051 · function

```
void nsvg__addShape(NSVGparser * p)
```

AST · строки 1051–1145

```
1053 Объявляет — NSVGattrib* attr = nsvg__getAttr(p);
1054 Объявляет — float scale = 1.0f;
1055 Объявляет — NSVGshape* shape;
1056 Объявляет — NSVGpath* path;
1057 Объявляет — int i;
1059 Если (p->plist == NULL)
1060   Завершает вызов без значения
1062 Записывает в shape значение (NSVGshape*)malloc(sizeof(NSVGshape))
1063 Если (shape == NULL)
1063   Переходит к метке — goto error;
1064 Вызывает memset(shape, 0, sizeof(NSVGshape))
1066 Вызывает memcpy(shape->id, attr->id, sizeof shape->id)
1067 Записывает в scale значение nsvg__getAverageScale(attr->xform)
1068 Записывает в shape->strokeWidth значение attr->strokeWidth * scale
1069 Записывает в shape->strokeDashOffset значение attr->strokeDashOffset * scale
1070 Записывает в shape->strokeDashCount значение (char)attr->strokeDashCount
1071 Цикл — for (i = 0; i < attr->strokeDashCount; i++)
1072   Записывает в shape->strokeDashArray[i] значение attr->strokeDashArray[i] * scale
1073 Записывает в shape->strokeLineJoin значение attr->strokeLineJoin
1074 Записывает в shape->strokeLineCap значение attr->strokeLineCap
1075 Записывает в shape->miterLimit значение attr->miterLimit
1076 Записывает в shape->fillRule значение attr->fillRule
1077 Записывает в shape->opacity значение attr->opacity
1079 Записывает в shape->paths значение p->plist
1080 Записывает в p->plist значение NULL
1083 Записывает в shape->bounds[0] значение shape->paths->bounds[0]
1084 Записывает в shape->bounds[1] значение shape->paths->bounds[1]
1085 Записывает в shape->bounds[2] значение shape->paths->bounds[2]
1086 Записывает в shape->bounds[3] значение shape->paths->bounds[3]
1087 Цикл — for (path = shape->paths->next; path != NULL; path = path->next)
1088   Записывает в shape->bounds[0] значение nsvg__minf(shape->bounds[0], path->bounds[0])
1089   Записывает в shape->bounds[1] значение nsvg__minf(shape->bounds[1], path->bounds[1])
1090   Записывает в shape->bounds[2] значение nsvg__maxf(shape->bounds[2], path->bounds[2])
1091   Записывает в shape->bounds[3] значение nsvg__maxf(shape->bounds[3], path->bounds[3])
1095 Если (attr->hasFill == 0)
1096   Записывает в shape->fill.type значение NSVG_PAINT_NONE
1098 Иначе
1098   Если (attr->hasFill == 1)
1099     Записывает в shape->fill.type значение NSVG_PAINT_COLOR
1100     Записывает в shape->fill.color значение attr->fillColor
1101     Обновляет shape->fill.color операцией |= с (unsigned int)(attr->fillOpacity * 255) << 24
1103   Иначе
1103     Если (attr->hasFill == 2)
1104       Объявляет — float inv[6], localBounds[4];
1105       Вызывает nsvg__xformInverse(inv, attr->xform)
1106       Вызывает nsvg__getLocalBounds(localBounds, shape, inv)
1107       Записывает в shape->fill.gradient значение nsvg__createGradient(p, attr->fillGradient, localBounds, &shape->fill.type)
1108       Если (shape->fill.gradient == NULL)
1109         Записывает в shape->fill.type значение NSVG_PAINT_NONE
1114 Если (attr->hasStroke == 0)
1115   Записывает в shape->stroke.type значение NSVG_PAINT_NONE
1117 Иначе
1117   Если (attr->hasStroke == 1)
1118     Записывает в shape->stroke.type значение NSVG_PAINT_COLOR
1119     Записывает в shape->stroke.color значение attr->strokeColor
1120     Обновляет shape->stroke.color операцией |= с (unsigned int)(attr->strokeOpacity * 255) << 24
1122   Иначе
1122     Если (attr->hasStroke == 2)
1123       Объявляет — float inv[6], localBounds[4];
1124       Вызывает nsvg__xformInverse(inv, attr->xform)
1125       Вызывает nsvg__getLocalBounds(localBounds, shape, inv)
1126       Записывает в shape->stroke.gradient значение nsvg__createGradient(p, attr->strokeGradient, localBounds, &shape->stroke.type)
1127       Если (shape->stroke.gradient == NULL)
1128         Записывает в shape->stroke.type значение NSVG_PAINT_NONE
1132 Записывает в shape->flags значение (attr->visible ? NSVG_FLAGS_VISIBLE : 0x00)
1135 Если (p->image->shapes == NULL)
1136   Записывает в p->image->shapes значение shape
1137 Иначе
1138   Записывает в p->shapesTail->next значение shape
1139 Записывает в p->shapesTail значение shape
1141 Завершает вызов без значения
1143 Операция — error: if (shape) free(shape);
```

<a id="sym-2089014"></a>

## nsvg__addPath

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1147 · function

```
void nsvg__addPath(NSVGparser * p,char closed)
```

AST · строки 1147–1202

```
1149 Объявляет — NSVGattrib* attr = nsvg__getAttr(p);
1150 Объявляет — NSVGpath* path = NULL;
1151 Объявляет — float bounds[4];
1152 Объявляет — float* curve;
1153 Объявляет — int i;
1155 Если (p->npts < 4)
1156   Завершает вызов без значения
1158 Если (closed)
1159   Вызывает nsvg__lineTo(p, p->pts[0], p->pts[1])
1161 Записывает в path значение (NSVGpath*)malloc(sizeof(NSVGpath))
1162 Если (path == NULL)
1162   Переходит к метке — goto error;
1163 Вызывает memset(path, 0, sizeof(NSVGpath))
1165 Записывает в path->pts значение (float*)malloc(p->npts * 2 * sizeof(float))
1166 Если (path->pts == NULL)
1166   Переходит к метке — goto error;
1167 Записывает в path->closed значение closed
1168 Записывает в path->npts значение p->npts
1171 Цикл — for (i = 0; i < p->npts; ++i)
1172   Вызывает nsvg__xformPoint(&path->pts[i * 2], &path->pts[i * 2 + 1], p->pts[i * 2], p->pts[i * 2 + 1], attr->xform)
1175 Цикл — for (i = 0; i < path->npts - 1; i += 3)
1176   Записывает в curve значение &path->pts[i * 2]
1177   Вызывает nsvg__curveBounds(bounds, curve)
1178   Если (i == 0)
1179     Записывает в path->bounds[0] значение bounds[0]
1180     Записывает в path->bounds[1] значение bounds[1]
1181     Записывает в path->bounds[2] значение bounds[2]
1182     Записывает в path->bounds[3] значение bounds[3]
1184   Иначе
1185     Записывает в path->bounds[0] значение nsvg__minf(path->bounds[0], bounds[0])
1186     Записывает в path->bounds[1] значение nsvg__minf(path->bounds[1], bounds[1])
1187     Записывает в path->bounds[2] значение nsvg__maxf(path->bounds[2], bounds[2])
1188     Записывает в path->bounds[3] значение nsvg__maxf(path->bounds[3], bounds[3])
1192 Записывает в path->next значение p->plist
1193 Записывает в p->plist значение path
1195 Завершает вызов без значения
1197 Операция — error: if (path != NULL) { if (path->pts != NULL) free(path->pts); free(path); }
```

<a id="sym-2089015"></a>

## nsvg__atof

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1205 · function

```
double nsvg__atof(const char * s)
```

AST · строки 1205–1262

```
1207 Объявляет — char* cur = (char*)s;
1208 Объявляет — char* end = NULL;
1209 Объявляет — double res = 0.0, sign = 1.0;
1210 Объявляет — long long intPart = 0, fracPart = 0;
1211 Объявляет — char hasIntPart = 0, hasFracPart = 0;
1214 Если (*cur == '+')
1215   Операция — cur++
1217 Иначе
1217   Если (*cur == '-')
1218     Записывает в sign значение -1
1219     Операция — cur++
1223 Если (nsvg__isdigit(*cur))
1225   Записывает в intPart значение strtoll(cur, &end, 10)
1226   Если (cur != end)
1227     Записывает в res значение (double)intPart
1228     Записывает в hasIntPart значение 1
1229     Записывает в cur значение end
1234 Если (*cur == '.')
1235   Операция — cur++
1236   Если (nsvg__isdigit(*cur))
1238     Записывает в fracPart значение strtoll(cur, &end, 10)
1239     Если (cur != end)
1240       Обновляет res операцией += с (double)fracPart / pow(10.0, (double)(end - cur))
1241       Записывает в hasFracPart значение 1
1242       Записывает в cur значение end
1248 Если (!hasIntPart && !hasFracPart)
1249   Возвращает 0.0
1252 Если (*cur == 'e' || *cur == 'E')
1253   Объявляет — long expPart = 0;
1254   Операция — cur++
1255   Записывает в expPart значение strtol(cur, &end, 10)
1256   Если (cur != end)
1257     Обновляет res операцией *= с pow(10.0, (double)expPart)
1261 Возвращает res * sign
```

<a id="sym-2089016"></a>

## nsvg__parseNumber

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1265 · function

```
const char * nsvg__parseNumber(const char * s,char * it,const int size)
```

AST · строки 1265–1306

```
1267 Объявляет — const int last = size - 1;
1268 Объявляет — int i = 0;
1271 Если (*s == '-' || *s == '+')
1272   Если (i < last)
1272     Записывает в it[i++] значение *s
1273   Операция — s++
1276 Цикл с условием — while (*s && nsvg__isdigit(*s))
1277   Если (i < last)
1277     Записывает в it[i++] значение *s
1278   Операция — s++
1280 Если (*s == '.')
1282   Если (i < last)
1282     Записывает в it[i++] значение *s
1283   Операция — s++
1285   Цикл с условием — while (*s && nsvg__isdigit(*s))
1286     Если (i < last)
1286       Записывает в it[i++] значение *s
1287     Операция — s++
1291 Если ((*s == 'e' || *s == 'E') && (s[1] != 'm' && s[1] != 'x'))
1292   Если (i < last)
1292     Записывает в it[i++] значение *s
1293   Операция — s++
1294   Если (*s == '-' || *s == '+')
1295     Если (i < last)
1295       Записывает в it[i++] значение *s
1296     Операция — s++
1298   Цикл с условием — while (*s && nsvg__isdigit(*s))
1299     Если (i < last)
1299       Записывает в it[i++] значение *s
1300     Операция — s++
1303 Записывает в it[i] значение '\0'
1305 Возвращает s
```

<a id="sym-2089017"></a>

## nsvg__getNextPathItem

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1308 · function

```
const char * nsvg__getNextPathItem(const char * s,char * it)
```

AST · строки 1308–1325

```
1310 Записывает в it[0] значение '\0'
1312 Цикл с условием — while (*s && (nsvg__isspace(*s) || *s == ','))
1312   Операция — s++
1313 Если (!*s)
1313   Возвращает s
1314 Если (*s == '-' || *s == '+' || *s == '.' || nsvg__isdigit(*s))
1315   Записывает в s значение nsvg__parseNumber(s, it, 64)
1317 Иначе
1319   Записывает в it[0] значение *s++
1320   Записывает в it[1] значение '\0'
1321   Возвращает s
1324 Возвращает s
```

<a id="sym-2089018"></a>

## nsvg__parseColorHex

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1327 · function

```
unsigned int nsvg__parseColorHex(const char * str)
```

AST · строки 1327–1347

```
1329 Объявляет — unsigned int c = 0, r = 0, g = 0, b = 0;
1330 Объявляет — int n = 0;
1331 Операция — str++
1333 Цикл с условием — while (str[n] && !nsvg__isspace(str[n]))
1334   Операция — n++
1335 Если (n == 6)
1336   Вызывает sscanf(str, "%x", &c)
1338 Иначе
1338   Если (n == 3)
1339     Вызывает sscanf(str, "%x", &c)
1340     Записывает в c значение (c & 0xf) | ((c & 0xf0) << 4) | ((c & 0xf00) << 8)
1341     Обновляет c операцией |= с c << 4
1343 Записывает в r значение (c >> 16) & 0xff
1344 Записывает в g значение (c >> 8) & 0xff
1345 Записывает в b значение c & 0xff
1346 Возвращает NSVG_RGB(r, g, b)
```

<a id="sym-2089019"></a>

## nsvg__parseColorRGB

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1349 · function

```
unsigned int nsvg__parseColorRGB(const char * str)
```

AST · строки 1349–1360

```
1351 Объявляет — int r = -1, g = -1, b = -1;
1352 Объявляет — char s1[32] = "", s2[32] = "";
1353 Вызывает sscanf(str + 4, "%d%[%%, \t]%d%[%%, \t]%d", &r, s1, &g, s2, &b)
1354 Если (strchr(s1, '%'))
1355   Возвращает NSVG_RGB((r * 255) / 100, (g * 255) / 100, (b * 255) / 100)
1357 Иначе
1358   Возвращает NSVG_RGB(r, g, b)
```

<a id="sym-2089020"></a>

## nsvg__parseColorName

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1521 · function

```
unsigned int nsvg__parseColorName(const char * str)
```

AST · строки 1521–1532

```
1523 Объявляет — int i, ncolors = sizeof(nsvg__colors) / sizeof(NSVGNamedColor);
1525 Цикл — for (i = 0; i < ncolors; i++)
1526   Если (strcmp(nsvg__colors[i].name, str) == 0)
1527     Возвращает nsvg__colors[i].color
1531 Возвращает NSVG_RGB(128, 128, 128)
```

<a id="sym-2089021"></a>

## nsvg__parseColor

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1534 · function

```
unsigned int nsvg__parseColor(const char * str)
```

AST · строки 1534–1544

```
1536 Объявляет — size_t len = 0;
1537 Цикл с условием — while (*str == ' ')
1537   Операция — ++str
1538 Записывает в len значение strlen(str)
1539 Если (len >= 1 && *str == '#')
1540   Возвращает nsvg__parseColorHex(str)
1541 Иначе
1541   Если (len >= 4 && str[0] == 'r' && str[1] == 'g' && str[2] == 'b' && str[3] == '(')
1542     Возвращает nsvg__parseColorRGB(str)
1543 Возвращает nsvg__parseColorName(str)
```

<a id="sym-2089022"></a>

## nsvg__parseOpacity

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1546 · function

```
float nsvg__parseOpacity(const char * str)
```

AST · строки 1546–1552

```
1548 Объявляет — float val = (float)nsvg__atof(str);
1549 Если (val < 0.0f)
1549   Записывает в val значение 0.0f
1550 Если (val > 1.0f)
1550   Записывает в val значение 1.0f
1551 Возвращает val
```

<a id="sym-2089023"></a>

## nsvg__parseMiterLimit

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1554 · function

```
float nsvg__parseMiterLimit(const char * str)
```

AST · строки 1554–1559

```
1556 Объявляет — float val = (float)nsvg__atof(str);
1557 Если (val < 0.0f)
1557   Записывает в val значение 0.0f
1558 Возвращает val
```

<a id="sym-2089024"></a>

## nsvg__parseUnits

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1561 · function

```
int nsvg__parseUnits(const char * units)
```

AST · строки 1561–1582

```
1563 Если (units[0] == 'p' && units[1] == 'x')
1564   Возвращает NSVG_UNITS_PX
1565 Иначе
1565   Если (units[0] == 'p' && units[1] == 't')
1566     Возвращает NSVG_UNITS_PT
1567   Иначе
1567     Если (units[0] == 'p' && units[1] == 'c')
1568       Возвращает NSVG_UNITS_PC
1569     Иначе
1569       Если (units[0] == 'm' && units[1] == 'm')
1570         Возвращает NSVG_UNITS_MM
1571       Иначе
1571         Если (units[0] == 'c' && units[1] == 'm')
1572           Возвращает NSVG_UNITS_CM
1573         Иначе
1573           Если (units[0] == 'i' && units[1] == 'n')
1574             Возвращает NSVG_UNITS_IN
1575           Иначе
1575             Если (units[0] == '%')
1576               Возвращает NSVG_UNITS_PERCENT
1577             Иначе
1577               Если (units[0] == 'e' && units[1] == 'm')
1578                 Возвращает NSVG_UNITS_EM
1579               Иначе
1579                 Если (units[0] == 'e' && units[1] == 'x')
1580                   Возвращает NSVG_UNITS_EX
1581 Возвращает NSVG_UNITS_USER
```

<a id="sym-2089025"></a>

## nsvg__parseCoordinateRaw

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1584 · function

```
NSVGcoordinate nsvg__parseCoordinateRaw(const char * str)
```

AST · строки 1584–1591

```
1586 Объявляет — NSVGcoordinate coord = { 0, NSVG_UNITS_USER };
1587 Объявляет — char buf[64];
1588 Записывает в coord.units значение nsvg__parseUnits(nsvg__parseNumber(str, buf, 64))
1589 Записывает в coord.value значение (float)nsvg__atof(buf)
1590 Возвращает coord
```

<a id="sym-2089026"></a>

## nsvg__coord

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1593 · function

```
NSVGcoordinate nsvg__coord(float v,int units)
```

AST · строки 1593–1597

```
1595 Объявляет — NSVGcoordinate coord = { v, units };
1596 Возвращает coord
```

<a id="sym-2089027"></a>

## nsvg__parseCoordinate

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1599 · function

```
float nsvg__parseCoordinate(NSVGparser * p,const char * str,float orig,float length)
```

AST · строки 1599–1603

```
1601 Объявляет — NSVGcoordinate coord = nsvg__parseCoordinateRaw(str);
1602 Возвращает nsvg__convertToPixels(p, coord, orig, length)
```

<a id="sym-2089028"></a>

## nsvg__parseTransformArgs

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1605 · function

```
int nsvg__parseTransformArgs(const char * str,float * args,int maxNa,int * na)
```

AST · строки 1605–1632

```
1607 Объявляет — const char* end;
1608 Объявляет — const char* ptr;
1609 Объявляет — char it[64];
1611 Записывает в *na значение 0
1612 Записывает в ptr значение str
1613 Цикл с условием — while (*ptr && *ptr != '(')
1613   Операция — ++ptr
1614 Если (*ptr == 0)
1615   Возвращает 1
1616 Записывает в end значение ptr
1617 Цикл с условием — while (*end && *end != ')')
1617   Операция — ++end
1618 Если (*end == 0)
1619   Возвращает 1
1621 Цикл с условием — while (ptr < end)
1622   Если (*ptr == '-' || *ptr == '+' || *ptr == '.' || nsvg__isdigit(*ptr))
1623     Если (*na >= maxNa)
1623       Возвращает 0
1624     Записывает в ptr значение nsvg__parseNumber(ptr, it, 64)
1625     Записывает в args[(*na)++] значение (float)nsvg__atof(it)
1627   Иначе
1628     Операция — ++ptr
1631 Возвращает (int)(end - str)
```

<a id="sym-2089029"></a>

## nsvg__parseMatrix

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1635 · function

```
int nsvg__parseMatrix(float * xform,const char * str)
```

AST · строки 1635–1643

```
1637 Объявляет — float t[6];
1638 Объявляет — int na = 0;
1639 Объявляет — int len = nsvg__parseTransformArgs(str, t, 6, &na);
1640 Если (na != 6)
1640   Возвращает len
1641 Вызывает memcpy(xform, t, sizeof(float) * 6)
1642 Возвращает len
```

<a id="sym-2089030"></a>

## nsvg__parseTranslate

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1645 · function

```
int nsvg__parseTranslate(float * xform,const char * str)
```

AST · строки 1645–1656

```
1647 Объявляет — float args[2];
1648 Объявляет — float t[6];
1649 Объявляет — int na = 0;
1650 Объявляет — int len = nsvg__parseTransformArgs(str, args, 2, &na);
1651 Если (na == 1)
1651   Записывает в args[1] значение 0.0
1653 Вызывает nsvg__xformSetTranslation(t, args[0], args[1])
1654 Вызывает memcpy(xform, t, sizeof(float) * 6)
1655 Возвращает len
```

<a id="sym-2089031"></a>

## nsvg__parseScale

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1658 · function

```
int nsvg__parseScale(float * xform,const char * str)
```

AST · строки 1658–1668

```
1660 Объявляет — float args[2];
1661 Объявляет — int na = 0;
1662 Объявляет — float t[6];
1663 Объявляет — int len = nsvg__parseTransformArgs(str, args, 2, &na);
1664 Если (na == 1)
1664   Записывает в args[1] значение args[0]
1665 Вызывает nsvg__xformSetScale(t, args[0], args[1])
1666 Вызывает memcpy(xform, t, sizeof(float) * 6)
1667 Возвращает len
```

<a id="sym-2089032"></a>

## nsvg__parseSkewX

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1670 · function

```
int nsvg__parseSkewX(float * xform,const char * str)
```

AST · строки 1670–1679

```
1672 Объявляет — float args[1];
1673 Объявляет — int na = 0;
1674 Объявляет — float t[6];
1675 Объявляет — int len = nsvg__parseTransformArgs(str, args, 1, &na);
1676 Вызывает nsvg__xformSetSkewX(t, args[0] / 180.0f * NSVG_PI)
1677 Вызывает memcpy(xform, t, sizeof(float) * 6)
1678 Возвращает len
```

<a id="sym-2089033"></a>

## nsvg__parseSkewY

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1681 · function

```
int nsvg__parseSkewY(float * xform,const char * str)
```

AST · строки 1681–1690

```
1683 Объявляет — float args[1];
1684 Объявляет — int na = 0;
1685 Объявляет — float t[6];
1686 Объявляет — int len = nsvg__parseTransformArgs(str, args, 1, &na);
1687 Вызывает nsvg__xformSetSkewY(t, args[0] / 180.0f * NSVG_PI)
1688 Вызывает memcpy(xform, t, sizeof(float) * 6)
1689 Возвращает len
```

<a id="sym-2089034"></a>

## nsvg__parseRotate

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1692 · function

```
int nsvg__parseRotate(float * xform,const char * str)
```

AST · строки 1692–1719

```
1694 Объявляет — float args[3];
1695 Объявляет — int na = 0;
1696 Объявляет — float m[6];
1697 Объявляет — float t[6];
1698 Объявляет — int len = nsvg__parseTransformArgs(str, args, 3, &na);
1699 Если (na == 1)
1700   Записывает в args[1] значение args[2] = 0.0f
1701 Вызывает nsvg__xformIdentity(m)
1703 Если (na > 1)
1704   Вызывает nsvg__xformSetTranslation(t, -args[1], -args[2])
1705   Вызывает nsvg__xformMultiply(m, t)
1708 Вызывает nsvg__xformSetRotation(t, args[0] / 180.0f * NSVG_PI)
1709 Вызывает nsvg__xformMultiply(m, t)
1711 Если (na > 1)
1712   Вызывает nsvg__xformSetTranslation(t, args[1], args[2])
1713   Вызывает nsvg__xformMultiply(m, t)
1716 Вызывает memcpy(xform, m, sizeof(float) * 6)
1718 Возвращает len
```

<a id="sym-2089035"></a>

## nsvg__parseTransform

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1721 · function

```
void nsvg__parseTransform(float * xform,const char * str)
```

AST · строки 1721–1746

```
1723 Объявляет — float t[6];
1724 Вызывает nsvg__xformIdentity(xform)
1725 Цикл с условием — while (*str)
1727   Если (strncmp(str, "matrix", 6) == 0)
1728     Обновляет str операцией += с nsvg__parseMatrix(t, str)
1729   Иначе
1729     Если (strncmp(str, "translate", 9) == 0)
1730       Обновляет str операцией += с nsvg__parseTranslate(t, str)
1731     Иначе
1731       Если (strncmp(str, "scale", 5) == 0)
1732         Обновляет str операцией += с nsvg__parseScale(t, str)
1733       Иначе
1733         Если (strncmp(str, "rotate", 6) == 0)
1734           Обновляет str операцией += с nsvg__parseRotate(t, str)
1735         Иначе
1735           Если (strncmp(str, "skewX", 5) == 0)
1736             Обновляет str операцией += с nsvg__parseSkewX(t, str)
1737           Иначе
1737             Если (strncmp(str, "skewY", 5) == 0)
1738               Обновляет str операцией += с nsvg__parseSkewY(t, str)
1739             Иначе
1740               Операция — ++str
1741               Переходит к следующей итерации — continue;
1744   Вызывает nsvg__xformPremultiply(xform, t)
```

<a id="sym-2089036"></a>

## nsvg__parseUrl

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1748 · function

```
void nsvg__parseUrl(char * id,const char * str)
```

AST · строки 1748–1759

```
1750 Объявляет — int i = 0;
1751 Обновляет str операцией += с 4
1752 Если (*str == '#')
1753   Операция — str++
1754 Цикл с условием — while (i < 63 && *str != ')')
1755   Записывает в id[i] значение *str++
1756   Операция — i++
1758 Записывает в id[i] значение '\0'
```

<a id="sym-2089037"></a>

## nsvg__parseLineCap

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1761 · function

```
char nsvg__parseLineCap(const char * str)
```

AST · строки 1761–1771

```
1763 Если (strcmp(str, "butt") == 0)
1764   Возвращает NSVG_CAP_BUTT
1765 Иначе
1765   Если (strcmp(str, "round") == 0)
1766     Возвращает NSVG_CAP_ROUND
1767   Иначе
1767     Если (strcmp(str, "square") == 0)
1768       Возвращает NSVG_CAP_SQUARE
1770 Возвращает NSVG_CAP_BUTT
```

<a id="sym-2089038"></a>

## nsvg__parseLineJoin

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1773 · function

```
char nsvg__parseLineJoin(const char * str)
```

AST · строки 1773–1783

```
1775 Если (strcmp(str, "miter") == 0)
1776   Возвращает NSVG_JOIN_MITER
1777 Иначе
1777   Если (strcmp(str, "round") == 0)
1778     Возвращает NSVG_JOIN_ROUND
1779   Иначе
1779     Если (strcmp(str, "bevel") == 0)
1780       Возвращает NSVG_JOIN_BEVEL
1782 Возвращает NSVG_JOIN_MITER
```

<a id="sym-2089039"></a>

## nsvg__parseFillRule

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1785 · function

```
char nsvg__parseFillRule(const char * str)
```

AST · строки 1785–1793

```
1787 Если (strcmp(str, "nonzero") == 0)
1788   Возвращает NSVG_FILLRULE_NONZERO
1789 Иначе
1789   Если (strcmp(str, "evenodd") == 0)
1790     Возвращает NSVG_FILLRULE_EVENODD
1792 Возвращает NSVG_FILLRULE_NONZERO
```

<a id="sym-2089040"></a>

## nsvg__getNextDashItem

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1795 · function

```
const char * nsvg__getNextDashItem(const char * s,char * it)
```

AST · строки 1795–1809

```
1797 Объявляет — int n = 0;
1798 Записывает в it[0] значение '\0'
1800 Цикл с условием — while (*s && (nsvg__isspace(*s) || *s == ','))
1800   Операция — s++
1802 Цикл с условием — while (*s && (!nsvg__isspace(*s) && *s != ','))
1803   Если (n < 63)
1804     Записывает в it[n++] значение *s
1805   Операция — s++
1807 Записывает в it[n++] значение '\0'
1808 Возвращает s
```

<a id="sym-2089041"></a>

## nsvg__parseStrokeDashArray

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1811 · function

```
int nsvg__parseStrokeDashArray(NSVGparser * p,const char * str,float * strokeDashArray)
```

AST · строки 1811–1835

```
1813 Объявляет — char item[64];
1814 Объявляет — int count = 0, i;
1815 Объявляет — float sum = 0.0f;
1818 Если (str[0] == 'n')
1819   Возвращает 0
1822 Цикл с условием — while (*str)
1823   Записывает в str значение nsvg__getNextDashItem(str, item)
1824   Если (!*item)
1824     Выходит из ближайшего цикла или switch — break;
1825   Если (count < NSVG_MAX_DASHES)
1826     Записывает в strokeDashArray[count++] значение fabsf(nsvg__parseCoordinate(p, item, 0.0f, nsvg__actualLength(p)))
1829 Цикл — for (i = 0; i < count; i++)
1830   Обновляет sum операцией += с strokeDashArray[i]
1831 Если (sum <= 1e-6f)
1832   Записывает в count значение 0
1834 Возвращает count
```

<a id="sym-2089042"></a>

## nsvg__parseStyle

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1837 · prototype

```
void nsvg__parseStyle(NSVGparser * p,const char * str)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089045)

<a id="sym-2089043"></a>

## nsvg__parseAttr

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1839 · function

```
int nsvg__parseAttr(NSVGparser * p,const char * name,const char * value)
```

AST · строки 1839–1943

```
1841 Объявляет — float xform[6];
1842 Объявляет — NSVGattrib* attr = nsvg__getAttr(p);
1843 Если (!attr)
1843   Возвращает 0
1845 Если (strcmp(name, "style") == 0)
1846   Вызывает nsvg__parseStyle(p, value)
1848 Иначе
1848   Если (strcmp(name, "display") == 0)
1849     Если (strcmp(value, "none") == 0)
1850       Записывает в attr->visible значение 0
1854   Иначе
1854     Если (strcmp(name, "fill") == 0)
1855       Если (strcmp(value, "none") == 0)
1856         Записывает в attr->hasFill значение 0
1858       Иначе
1858         Если (strncmp(value, "url(", 4) == 0)
1859           Записывает в attr->hasFill значение 2
1860           Вызывает nsvg__parseUrl(attr->fillGradient, value)
1862         Иначе
1863           Записывает в attr->hasFill значение 1
1864           Записывает в attr->fillColor значение nsvg__parseColor(value)
1867     Иначе
1867       Если (strcmp(name, "opacity") == 0)
1868         Записывает в attr->opacity значение nsvg__parseOpacity(value)
1870       Иначе
1870         Если (strcmp(name, "fill-opacity") == 0)
1871           Записывает в attr->fillOpacity значение nsvg__parseOpacity(value)
1873         Иначе
1873           Если (strcmp(name, "stroke") == 0)
1874             Если (strcmp(value, "none") == 0)
1875               Записывает в attr->hasStroke значение 0
1877             Иначе
1877               Если (strncmp(value, "url(", 4) == 0)
1878                 Записывает в attr->hasStroke значение 2
1879                 Вызывает nsvg__parseUrl(attr->strokeGradient, value)
1881               Иначе
1882                 Записывает в attr->hasStroke значение 1
1883                 Записывает в attr->strokeColor значение nsvg__parseColor(value)
1886           Иначе
1886             Если (strcmp(name, "stroke-width") == 0)
1887               Записывает в attr->strokeWidth значение nsvg__parseCoordinate(p, value, 0.0f, nsvg__actualLength(p))
1889             Иначе
1889               Если (strcmp(name, "stroke-dasharray") == 0)
1890                 Записывает в attr->strokeDashCount значение nsvg__parseStrokeDashArray(p, value, attr->strokeDashArray)
1892               Иначе
1892                 Если (strcmp(name, "stroke-dashoffset") == 0)
1893                   Записывает в attr->strokeDashOffset значение nsvg__parseCoordinate(p, value, 0.0f, nsvg__actualLength(p))
1895                 Иначе
1895                   Если (strcmp(name, "stroke-opacity") == 0)
1896                     Записывает в attr->strokeOpacity значение nsvg__parseOpacity(value)
1898                   Иначе
1898                     Если (strcmp(name, "stroke-linecap") == 0)
1899                       Записывает в attr->strokeLineCap значение nsvg__parseLineCap(value)
1901                     Иначе
1901                       Если (strcmp(name, "stroke-linejoin") == 0)
1902                         Записывает в attr->strokeLineJoin значение nsvg__parseLineJoin(value)
1904                       Иначе
1904                         Если (strcmp(name, "stroke-miterlimit") == 0)
1905                           Записывает в attr->miterLimit значение nsvg__parseMiterLimit(value)
1907                         Иначе
1907                           Если (strcmp(name, "fill-rule") == 0)
1908                             Записывает в attr->fillRule значение nsvg__parseFillRule(value)
1910                           Иначе
1910                             Если (strcmp(name, "font-size") == 0)
1911                               Записывает в attr->fontSize значение nsvg__parseCoordinate(p, value, 0.0f, nsvg__actualLength(p))
1913                             Иначе
1913                               Если (strcmp(name, "transform") == 0)
1914                                 Вызывает nsvg__parseTransform(xform, value)
1915                                 Вызывает nsvg__xformPremultiply(attr->xform, xform)
1917                               Иначе
1917                                 Если (strcmp(name, "stop-color") == 0)
1918                                   Записывает в attr->stopColor значение nsvg__parseColor(value)
1920                                 Иначе
1920                                   Если (strcmp(name, "stop-opacity") == 0)
1921                                     Записывает в attr->stopOpacity значение nsvg__parseOpacity(value)
1923                                   Иначе
1923                                     Если (strcmp(name, "offset") == 0)
1924                                       Записывает в attr->stopOffset значение nsvg__parseCoordinate(p, value, 0.0f, 1.0f)
1926                                     Иначе
1926                                       Если (strcmp(name, "id") == 0)
1927                                         Вызывает strncpy(attr->id, value, 63)
1928                                         Записывает в attr->id[63] значение '\0'
1930                                       Иначе
1930                                         Если (strcmp(name, "class") == 0)
1931                                           Объявляет — NSVGstyles* style = p->styles;
1932                                           Цикл с условием — while (style)
1933                                             Если (strcmp(style->name + 1, value) == 0)
1934                                               Вызывает nsvg__parseStyle(p, style->description)
1936                                             Записывает в style значение style->next
1939                                         Иначе
1940                                           Возвращает 0
1942 Возвращает 1
```

<a id="sym-2089044"></a>

## nsvg__parseNameValue

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1945 · function

```
int nsvg__parseNameValue(NSVGparser * p,const char * start,const char * end)
```

AST · строки 1945–1980

```
1947 Объявляет — const char* str;
1948 Объявляет — const char* val;
1949 Объявляет — char name[512];
1950 Объявляет — char value[512];
1951 Объявляет — int n;
1953 Если (*start == 0)
1955   Возвращает 0
1958 Записывает в str значение start
1959 Цикл с условием — while (str < end && *str != ':')
1959   Операция — ++str
1961 Записывает в val значение str
1964 Цикл с условием — while (str > start && (*str == ':' || nsvg__isspace(*str)))
1964   Операция — --str
1965 Операция — ++str
1967 Записывает в n значение (int)(str - start)
1968 Если (n > 511)
1968   Записывает в n значение 511
1969 Если (n)
1969   Вызывает memcpy(name, start, n)
1970 Записывает в name[n] значение 0
1972 Цикл с условием — while (val < end && (*val == ':' || nsvg__isspace(*val)))
1972   Операция — ++val
1974 Записывает в n значение (int)(end - val)
1975 Если (n > 511)
1975   Записывает в n значение 511
1976 Если (n)
1976   Вызывает memcpy(value, val, n)
1977 Записывает в value[n] значение 0
1979 Возвращает nsvg__parseAttr(p, name, value)
```

<a id="sym-2089045"></a>

## nsvg__parseStyle

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 1982 · function

```
void nsvg__parseStyle(NSVGparser * p,const char * str)
```

AST · строки 1982–2001

```
1984 Объявляет — const char* start;
1985 Объявляет — const char* end;
1987 Цикл с условием — while (*str)
1989   Цикл с условием — while (*str && nsvg__isspace(*str))
1989     Операция — ++str
1990   Записывает в start значение str
1991   Цикл с условием — while (*str && *str != ';')
1991     Операция — ++str
1992   Записывает в end значение str
1995   Цикл с условием — while (end > start && (*end == ';' || nsvg__isspace(*end)))
1995     Операция — --end
1996   Операция — ++end
1998   Вызывает nsvg__parseNameValue(p, start, end)
1999   Если (*str)
1999     Операция — ++str
```

<a id="sym-2089046"></a>

## nsvg__parseAttribs

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2003 · function

```
void nsvg__parseAttribs(NSVGparser * p,const char ** attr)
```

AST · строки 2003–2013

```
2005 Объявляет — int i;
2006 Цикл — for (i = 0; attr[i]; i += 2)
2008   Если (strcmp(attr[i], "style") == 0)
2009     Вызывает nsvg__parseStyle(p, attr[i + 1])
2010   Иначе
2011     Вызывает nsvg__parseAttr(p, attr[i], attr[i + 1])
```

<a id="sym-2089047"></a>

## nsvg__getArgsPerElement

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2015 · function

```
int nsvg__getArgsPerElement(char cmd)
```

AST · строки 2015–2043

```
2017 Выбор ветви — switch (cmd)
2018   Ветка 'v'
2019   Ветка 'V'
2020   Ветка 'h'
2021   Ветка 'H'
2022     Возвращает 1
2023   Ветка 'm'
2024   Ветка 'M'
2025   Ветка 'l'
2026   Ветка 'L'
2027   Ветка 't'
2028   Ветка 'T'
2029     Возвращает 2
2030   Ветка 'q'
2031   Ветка 'Q'
2032   Ветка 's'
2033   Ветка 'S'
2034     Возвращает 4
2035   Ветка 'c'
2036   Ветка 'C'
2037     Возвращает 6
2038   Ветка 'a'
2039   Ветка 'A'
2040     Возвращает 7
2042 Возвращает 0
```

<a id="sym-2089048"></a>

## nsvg__pathMoveTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2045 · function

```
void nsvg__pathMoveTo(NSVGparser * p,float * cpx,float * cpy,float * args,int rel)
```

AST · строки 2045–2056

```
2047 Если (rel)
2048   Обновляет *cpx операцией += с args[0]
2049   Обновляет *cpy операцией += с args[1]
2051 Иначе
2052   Записывает в *cpx значение args[0]
2053   Записывает в *cpy значение args[1]
2055 Вызывает nsvg__moveTo(p, *cpx, *cpy)
```

<a id="sym-2089049"></a>

## nsvg__pathLineTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2058 · function

```
void nsvg__pathLineTo(NSVGparser * p,float * cpx,float * cpy,float * args,int rel)
```

AST · строки 2058–2069

```
2060 Если (rel)
2061   Обновляет *cpx операцией += с args[0]
2062   Обновляет *cpy операцией += с args[1]
2064 Иначе
2065   Записывает в *cpx значение args[0]
2066   Записывает в *cpy значение args[1]
2068 Вызывает nsvg__lineTo(p, *cpx, *cpy)
```

<a id="sym-2089050"></a>

## nsvg__pathHLineTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2071 · function

```
void nsvg__pathHLineTo(NSVGparser * p,float * cpx,float * cpy,float * args,int rel)
```

AST · строки 2071–2078

```
2073 Если (rel)
2074   Обновляет *cpx операцией += с args[0]
2075 Иначе
2076   Записывает в *cpx значение args[0]
2077 Вызывает nsvg__lineTo(p, *cpx, *cpy)
```

<a id="sym-2089051"></a>

## nsvg__pathVLineTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2080 · function

```
void nsvg__pathVLineTo(NSVGparser * p,float * cpx,float * cpy,float * args,int rel)
```

AST · строки 2080–2087

```
2082 Если (rel)
2083   Обновляет *cpy операцией += с args[0]
2084 Иначе
2085   Записывает в *cpy значение args[0]
2086 Вызывает nsvg__lineTo(p, *cpx, *cpy)
```

<a id="sym-2089052"></a>

## nsvg__pathCubicBezTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2089 · function

```
void nsvg__pathCubicBezTo(NSVGparser * p,float * cpx,float * cpy,float * cpx2,float * cpy2,float * args,int rel)
```

AST · строки 2089–2117

```
2092 Объявляет — float x2, y2, cx1, cy1, cx2, cy2;
2094 Если (rel)
2095   Записывает в cx1 значение *cpx + args[0]
2096   Записывает в cy1 значение *cpy + args[1]
2097   Записывает в cx2 значение *cpx + args[2]
2098   Записывает в cy2 значение *cpy + args[3]
2099   Записывает в x2 значение *cpx + args[4]
2100   Записывает в y2 значение *cpy + args[5]
2102 Иначе
2103   Записывает в cx1 значение args[0]
2104   Записывает в cy1 значение args[1]
2105   Записывает в cx2 значение args[2]
2106   Записывает в cy2 значение args[3]
2107   Записывает в x2 значение args[4]
2108   Записывает в y2 значение args[5]
2111 Вызывает nsvg__cubicBezTo(p, cx1, cy1, cx2, cy2, x2, y2)
2113 Записывает в *cpx2 значение cx2
2114 Записывает в *cpy2 значение cy2
2115 Записывает в *cpx значение x2
2116 Записывает в *cpy значение y2
```

<a id="sym-2089053"></a>

## nsvg__pathCubicBezShortTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2119 · function

```
void nsvg__pathCubicBezShortTo(NSVGparser * p,float * cpx,float * cpy,float * cpx2,float * cpy2,float * args,int rel)
```

AST · строки 2119–2148

```
2122 Объявляет — float x1, y1, x2, y2, cx1, cy1, cx2, cy2;
2124 Записывает в x1 значение *cpx
2125 Записывает в y1 значение *cpy
2126 Если (rel)
2127   Записывает в cx2 значение *cpx + args[0]
2128   Записывает в cy2 значение *cpy + args[1]
2129   Записывает в x2 значение *cpx + args[2]
2130   Записывает в y2 значение *cpy + args[3]
2132 Иначе
2133   Записывает в cx2 значение args[0]
2134   Записывает в cy2 значение args[1]
2135   Записывает в x2 значение args[2]
2136   Записывает в y2 значение args[3]
2139 Записывает в cx1 значение 2 * x1 - *cpx2
2140 Записывает в cy1 значение 2 * y1 - *cpy2
2142 Вызывает nsvg__cubicBezTo(p, cx1, cy1, cx2, cy2, x2, y2)
2144 Записывает в *cpx2 значение cx2
2145 Записывает в *cpy2 значение cy2
2146 Записывает в *cpx значение x2
2147 Записывает в *cpy значение y2
```

<a id="sym-2089054"></a>

## nsvg__pathQuadBezTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2150 · function

```
void nsvg__pathQuadBezTo(NSVGparser * p,float * cpx,float * cpy,float * cpx2,float * cpy2,float * args,int rel)
```

AST · строки 2150–2183

```
2153 Объявляет — float x1, y1, x2, y2, cx, cy;
2154 Объявляет — float cx1, cy1, cx2, cy2;
2156 Записывает в x1 значение *cpx
2157 Записывает в y1 значение *cpy
2158 Если (rel)
2159   Записывает в cx значение *cpx + args[0]
2160   Записывает в cy значение *cpy + args[1]
2161   Записывает в x2 значение *cpx + args[2]
2162   Записывает в y2 значение *cpy + args[3]
2164 Иначе
2165   Записывает в cx значение args[0]
2166   Записывает в cy значение args[1]
2167   Записывает в x2 значение args[2]
2168   Записывает в y2 значение args[3]
2172 Записывает в cx1 значение x1 + 2.0f / 3.0f * (cx - x1)
2173 Записывает в cy1 значение y1 + 2.0f / 3.0f * (cy - y1)
2174 Записывает в cx2 значение x2 + 2.0f / 3.0f * (cx - x2)
2175 Записывает в cy2 значение y2 + 2.0f / 3.0f * (cy - y2)
2177 Вызывает nsvg__cubicBezTo(p, cx1, cy1, cx2, cy2, x2, y2)
2179 Записывает в *cpx2 значение cx
2180 Записывает в *cpy2 значение cy
2181 Записывает в *cpx значение x2
2182 Записывает в *cpy значение y2
```

<a id="sym-2089055"></a>

## nsvg__pathQuadBezShortTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2185 · function

```
void nsvg__pathQuadBezShortTo(NSVGparser * p,float * cpx,float * cpy,float * cpx2,float * cpy2,float * args,int rel)
```

AST · строки 2185–2217

```
2188 Объявляет — float x1, y1, x2, y2, cx, cy;
2189 Объявляет — float cx1, cy1, cx2, cy2;
2191 Записывает в x1 значение *cpx
2192 Записывает в y1 значение *cpy
2193 Если (rel)
2194   Записывает в x2 значение *cpx + args[0]
2195   Записывает в y2 значение *cpy + args[1]
2197 Иначе
2198   Записывает в x2 значение args[0]
2199   Записывает в y2 значение args[1]
2202 Записывает в cx значение 2 * x1 - *cpx2
2203 Записывает в cy значение 2 * y1 - *cpy2
2206 Записывает в cx1 значение x1 + 2.0f / 3.0f * (cx - x1)
2207 Записывает в cy1 значение y1 + 2.0f / 3.0f * (cy - y1)
2208 Записывает в cx2 значение x2 + 2.0f / 3.0f * (cx - x2)
2209 Записывает в cy2 значение y2 + 2.0f / 3.0f * (cy - y2)
2211 Вызывает nsvg__cubicBezTo(p, cx1, cy1, cx2, cy2, x2, y2)
2213 Записывает в *cpx2 значение cx
2214 Записывает в *cpy2 значение cy
2215 Записывает в *cpx значение x2
2216 Записывает в *cpy значение y2
```

<a id="sym-2089056"></a>

## nsvg__sqr

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2219 · function

```
float nsvg__sqr(float x)
```

AST · строки 2219–2219

```
2219 Возвращает x * x
```

<a id="sym-2089057"></a>

## nsvg__vmag

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2220 · function

```
float nsvg__vmag(float x,float y)
```

Возвращает результат sqrtf с аргументами x * x + y * y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2220–2220

```
2220 Возвращает sqrtf(x * x + y * y)
```

<a id="sym-2089058"></a>

## nsvg__vecrat

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2222 · function

```
float nsvg__vecrat(float ux,float uy,float vx,float vy)
```

AST · строки 2222–2225

```
2224 Возвращает (ux * vx + uy * vy) / (nsvg__vmag(ux, uy) * nsvg__vmag(vx, vy))
```

<a id="sym-2089059"></a>

## nsvg__vecang

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2227 · function

```
float nsvg__vecang(float ux,float uy,float vx,float vy)
```

AST · строки 2227–2233

```
2229 Объявляет — float r = nsvg__vecrat(ux, uy, vx, vy);
2230 Если (r < -1.0f)
2230   Записывает в r значение -1.0f
2231 Если (r > 1.0f)
2231   Записывает в r значение 1.0f
2232 Возвращает ((ux * vy < uy* vx) ? -1.0f : 1.0f) * acosf(r)
```

<a id="sym-2089060"></a>

## nsvg__pathArcTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2235 · function

```
void nsvg__pathArcTo(NSVGparser * p,float * cpx,float * cpy,float * args,int rel)
```

AST · строки 2235–2350

```
2238 Объявляет — float rx, ry, rotx;
2239 Объявляет — float x1, y1, x2, y2, cx, cy, dx, dy, d;
2240 Объявляет — float x1p, y1p, cxp, cyp, s, sa, sb;
2241 Объявляет — float ux, uy, vx, vy, a1, da;
2242 Объявляет — float x, y, tanx, tany, a, px = 0, py = 0, ptanx = 0, ptany = 0, t[6];
2243 Объявляет — float sinrx, cosrx;
2244 Объявляет — int fa, fs;
2245 Объявляет — int i, ndivs;
2246 Объявляет — float hda, kappa;
2248 Записывает в rx значение fabsf(args[0])
2249 Записывает в ry значение fabsf(args[1])
2250 Записывает в rotx значение args[2] / 180.0f * NSVG_PI
2251 Записывает в fa значение fabsf(args[3]) > 1e-6 ? 1 : 0
2252 Записывает в fs значение fabsf(args[4]) > 1e-6 ? 1 : 0
2253 Записывает в x1 значение *cpx
2254 Записывает в y1 значение *cpy
2255 Если (rel)
2256   Записывает в x2 значение *cpx + args[5]
2257   Записывает в y2 значение *cpy + args[6]
2259 Иначе
2260   Записывает в x2 значение args[5]
2261   Записывает в y2 значение args[6]
2264 Записывает в dx значение x1 - x2
2265 Записывает в dy значение y1 - y2
2266 Записывает в d значение sqrtf(dx * dx + dy * dy)
2267 Если (d < 1e-6f || rx < 1e-6f || ry < 1e-6f)
2269   Вызывает nsvg__lineTo(p, x2, y2)
2270   Записывает в *cpx значение x2
2271   Записывает в *cpy значение y2
2272   Завершает вызов без значения
2275 Записывает в sinrx значение sinf(rotx)
2276 Записывает в cosrx значение cosf(rotx)
2281 Записывает в x1p значение cosrx * dx / 2.0f + sinrx * dy / 2.0f
2282 Записывает в y1p значение -sinrx * dx / 2.0f + cosrx * dy / 2.0f
2283 Записывает в d значение nsvg__sqr(x1p) / nsvg__sqr(rx) + nsvg__sqr(y1p) / nsvg__sqr(ry)
2284 Если (d > 1)
2285   Записывает в d значение sqrtf(d)
2286   Обновляет rx операцией *= с d
2287   Обновляет ry операцией *= с d
2290 Записывает в s значение 0.0f
2291 Записывает в sa значение nsvg__sqr(rx) * nsvg__sqr(ry) - nsvg__sqr(rx) * nsvg__sqr(y1p) - nsvg__sqr(ry) * nsvg__sqr(x1p)
2292 Записывает в sb значение nsvg__sqr(rx) * nsvg__sqr(y1p) + nsvg__sqr(ry) * nsvg__sqr(x1p)
2293 Если (sa < 0.0f)
2293   Записывает в sa значение 0.0f
2294 Если (sb > 0.0f)
2295   Записывает в s значение sqrtf(sa / sb)
2296 Если (fa == fs)
2297   Записывает в s значение -s
2298 Записывает в cxp значение s * rx * y1p / ry
2299 Записывает в cyp значение s * -ry * x1p / rx
2302 Записывает в cx значение (x1 + x2) / 2.0f + cosrx * cxp - sinrx * cyp
2303 Записывает в cy значение (y1 + y2) / 2.0f + sinrx * cxp + cosrx * cyp
2306 Записывает в ux значение (x1p - cxp) / rx
2307 Записывает в uy значение (y1p - cyp) / ry
2308 Записывает в vx значение (-x1p - cxp) / rx
2309 Записывает в vy значение (-y1p - cyp) / ry
2310 Записывает в a1 значение nsvg__vecang(1.0f, 0.0f, ux, uy)
2311 Записывает в da значение nsvg__vecang(ux, uy, vx, vy)
2316 Если (fs == 0 && da > 0)
2317   Обновляет da операцией -= с 2 * NSVG_PI
2318 Иначе
2318   Если (fs == 1 && da < 0)
2319     Обновляет da операцией += с 2 * NSVG_PI
2322 Записывает в t[0] значение cosrx
2322 Записывает в t[1] значение sinrx
2323 Записывает в t[2] значение -sinrx
2323 Записывает в t[3] значение cosrx
2324 Записывает в t[4] значение cx
2324 Записывает в t[5] значение cy
2328 Записывает в ndivs значение (int)(fabsf(da) / (NSVG_PI * 0.5f) + 1.0f)
2329 Записывает в hda значение (da / (float)ndivs) / 2.0f
2330 Записывает в kappa значение fabsf(4.0f / 3.0f * (1.0f - cosf(hda)) / sinf(hda))
2331 Если (da < 0.0f)
2332   Записывает в kappa значение -kappa
2334 Цикл — for (i = 0; i <= ndivs; i++)
2335   Записывает в a значение a1 + da * ((float)i / (float)ndivs)
2336   Записывает в dx значение cosf(a)
2337   Записывает в dy значение sinf(a)
2338   Вызывает nsvg__xformPoint(&x, &y, dx * rx, dy * ry, t)
2339   Вызывает nsvg__xformVec(&tanx, &tany, -dy * rx * kappa, dx * ry * kappa, t)
2340   Если (i > 0)
2341     Вызывает nsvg__cubicBezTo(p, px + ptanx, py + ptany, x - tanx, y - tany, x, y)
2342   Записывает в px значение x
2343   Записывает в py значение y
2344   Записывает в ptanx значение tanx
2345   Записывает в ptany значение tany
2348 Записывает в *cpx значение x2
2349 Записывает в *cpy значение y2
```

<a id="sym-2089061"></a>

## nsvg__parsePath

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2352 · function

```
void nsvg__parsePath(NSVGparser * p,const char ** attr)
```

AST · строки 2352–2485

```
2354 Объявляет — const char* s = NULL;
2355 Объявляет — char cmd = '\0';
2356 Объявляет — float args[10];
2357 Объявляет — int nargs;
2358 Объявляет — int rargs = 0;
2359 Объявляет — float cpx, cpy, cpx2, cpy2;
2360 Объявляет — const char* tmp[4];
2361 Объявляет — char closedFlag;
2362 Объявляет — int i;
2363 Объявляет — char item[64];
2365 Цикл — for (i = 0; attr[i]; i += 2)
2366   Если (strcmp(attr[i], "d") == 0)
2367     Записывает в s значение attr[i + 1]
2369   Иначе
2370     Записывает в tmp[0] значение attr[i]
2371     Записывает в tmp[1] значение attr[i + 1]
2372     Записывает в tmp[2] значение 0
2373     Записывает в tmp[3] значение 0
2374     Вызывает nsvg__parseAttribs(p, tmp)
2378 Если (s)
2379   Вызывает nsvg__resetPath(p)
2380   Записывает в cpx значение 0
2380   Записывает в cpy значение 0
2381   Записывает в cpx2 значение 0
2381   Записывает в cpy2 значение 0
2382   Записывает в closedFlag значение 0
2383   Записывает в nargs значение 0
2385   Цикл с условием — while (*s)
2386     Записывает в s значение nsvg__getNextPathItem(s, item)
2387     Если (!*item)
2387       Выходит из ближайшего цикла или switch — break;
2388     Если (nsvg__isnum(item[0]))
2389       Если (nargs < 10)
2390         Записывает в args[nargs++] значение (float)nsvg__atof(item)
2391       Если (nargs >= rargs)
2392         Выбор ветви — switch (cmd)
2393           Ветка 'm'
2394           Ветка 'M'
2395             Вызывает nsvg__pathMoveTo(p, &cpx, &cpy, args, cmd == 'm' ? 1 : 0)
2398             Записывает в cmd значение (cmd == 'm') ? 'l' : 'L'
2399             Записывает в rargs значение nsvg__getArgsPerElement(cmd)
2400             Записывает в cpx2 значение cpx
2400             Записывает в cpy2 значение cpy
2401             Выходит из ближайшего цикла или switch — break;
2402           Ветка 'l'
2403           Ветка 'L'
2404             Вызывает nsvg__pathLineTo(p, &cpx, &cpy, args, cmd == 'l' ? 1 : 0)
2405             Записывает в cpx2 значение cpx
2405             Записывает в cpy2 значение cpy
2406             Выходит из ближайшего цикла или switch — break;
2407           Ветка 'H'
2408           Ветка 'h'
2409             Вызывает nsvg__pathHLineTo(p, &cpx, &cpy, args, cmd == 'h' ? 1 : 0)
2410             Записывает в cpx2 значение cpx
2410             Записывает в cpy2 значение cpy
2411             Выходит из ближайшего цикла или switch — break;
2412           Ветка 'V'
2413           Ветка 'v'
2414             Вызывает nsvg__pathVLineTo(p, &cpx, &cpy, args, cmd == 'v' ? 1 : 0)
2415             Записывает в cpx2 значение cpx
2415             Записывает в cpy2 значение cpy
2416             Выходит из ближайшего цикла или switch — break;
2417           Ветка 'C'
2418           Ветка 'c'
2419             Вызывает nsvg__pathCubicBezTo(p, &cpx, &cpy, &cpx2, &cpy2, args, cmd == 'c' ? 1 : 0)
2420             Выходит из ближайшего цикла или switch — break;
2421           Ветка 'S'
2422           Ветка 's'
2423             Вызывает nsvg__pathCubicBezShortTo(p, &cpx, &cpy, &cpx2, &cpy2, args, cmd == 's' ? 1 : 0)
2424             Выходит из ближайшего цикла или switch — break;
2425           Ветка 'Q'
2426           Ветка 'q'
2427             Вызывает nsvg__pathQuadBezTo(p, &cpx, &cpy, &cpx2, &cpy2, args, cmd == 'q' ? 1 : 0)
2428             Выходит из ближайшего цикла или switch — break;
2429           Ветка 'T'
2430           Ветка 't'
2431             Вызывает nsvg__pathQuadBezShortTo(p, &cpx, &cpy, &cpx2, &cpy2, args, cmd == 't' ? 1 : 0)
2432             Выходит из ближайшего цикла или switch — break;
2433           Ветка 'A'
2434           Ветка 'a'
2435             Вызывает nsvg__pathArcTo(p, &cpx, &cpy, args, cmd == 'a' ? 1 : 0)
2436             Записывает в cpx2 значение cpx
2436             Записывает в cpy2 значение cpy
2437             Выходит из ближайшего цикла или switch — break;
2438           Ветка default
2439             Если (nargs >= 2)
2440               Записывает в cpx значение args[nargs - 2]
2441               Записывает в cpy значение args[nargs - 1]
2442               Записывает в cpx2 значение cpx
2442               Записывает в cpy2 значение cpy
2444             Выходит из ближайшего цикла или switch — break;
2446         Записывает в nargs значение 0
2449     Иначе
2450       Записывает в cmd значение item[0]
2451       Записывает в rargs значение nsvg__getArgsPerElement(cmd)
2452       Если (cmd == 'M' || cmd == 'm')
2454         Если (p->npts > 0)
2455           Вызывает nsvg__addPath(p, closedFlag)
2457         Вызывает nsvg__resetPath(p)
2458         Записывает в closedFlag значение 0
2459         Записывает в nargs значение 0
2461       Иначе
2461         Если (cmd == 'Z' || cmd == 'z')
2462           Записывает в closedFlag значение 1
2464           Если (p->npts > 0)
2466             Записывает в cpx значение p->pts[0]
2467             Записывает в cpy значение p->pts[1]
2468             Записывает в cpx2 значение cpx
2468             Записывает в cpy2 значение cpy
2469             Вызывает nsvg__addPath(p, closedFlag)
2472           Вызывает nsvg__resetPath(p)
2473           Вызывает nsvg__moveTo(p, cpx, cpy)
2474           Записывает в closedFlag значение 0
2475           Записывает в nargs значение 0
2480   Если (p->npts)
2481     Вызывает nsvg__addPath(p, closedFlag)
2484 Вызывает nsvg__addShape(p)
```

<a id="sym-2089062"></a>

## nsvg__parseRect

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2487 · function

```
void nsvg__parseRect(NSVGparser * p,const char ** attr)
```

AST · строки 2487–2541

```
2489 Объявляет — float x = 0.0f;
2490 Объявляет — float y = 0.0f;
2491 Объявляет — float w = 0.0f;
2492 Объявляет — float h = 0.0f;
2493 Объявляет — float rx = -1.0f;
2494 Объявляет — float ry = -1.0f;
2495 Объявляет — int i;
2497 Цикл — for (i = 0; attr[i]; i += 2)
2498   Если (!nsvg__parseAttr(p, attr[i], attr[i + 1]))
2499     Если (strcmp(attr[i], "x") == 0)
2499       Записывает в x значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigX(p), nsvg__actualWidth(p))
2500     Если (strcmp(attr[i], "y") == 0)
2500       Записывает в y значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigY(p), nsvg__actualHeight(p))
2501     Если (strcmp(attr[i], "width") == 0)
2501       Записывает в w значение nsvg__parseCoordinate(p, attr[i + 1], 0.0f, nsvg__actualWidth(p))
2502     Если (strcmp(attr[i], "height") == 0)
2502       Записывает в h значение nsvg__parseCoordinate(p, attr[i + 1], 0.0f, nsvg__actualHeight(p))
2503     Если (strcmp(attr[i], "rx") == 0)
2503       Записывает в rx значение fabsf(nsvg__parseCoordinate(p, attr[i + 1], 0.0f, nsvg__actualWidth(p)))
2504     Если (strcmp(attr[i], "ry") == 0)
2504       Записывает в ry значение fabsf(nsvg__parseCoordinate(p, attr[i + 1], 0.0f, nsvg__actualHeight(p)))
2508 Если (rx < 0.0f && ry > 0.0f)
2508   Записывает в rx значение ry
2509 Если (ry < 0.0f && rx > 0.0f)
2509   Записывает в ry значение rx
2510 Если (rx < 0.0f)
2510   Записывает в rx значение 0.0f
2511 Если (ry < 0.0f)
2511   Записывает в ry значение 0.0f
2512 Если (rx > w / 2.0f)
2512   Записывает в rx значение w / 2.0f
2513 Если (ry > h / 2.0f)
2513   Записывает в ry значение h / 2.0f
2515 Если (w != 0.0f && h != 0.0f)
2516   Вызывает nsvg__resetPath(p)
2518   Если (rx < 0.00001f || ry < 0.0001f)
2519     Вызывает nsvg__moveTo(p, x, y)
2520     Вызывает nsvg__lineTo(p, x + w, y)
2521     Вызывает nsvg__lineTo(p, x + w, y + h)
2522     Вызывает nsvg__lineTo(p, x, y + h)
2524   Иначе
2526     Вызывает nsvg__moveTo(p, x + rx, y)
2527     Вызывает nsvg__lineTo(p, x + w - rx, y)
2528     Вызывает nsvg__cubicBezTo(p, x + w - rx * (1 - NSVG_KAPPA90), y, x + w, y + ry * (1 - NSVG_KAPPA90), x + w, y + ry)
2529     Вызывает nsvg__lineTo(p, x + w, y + h - ry)
2530     Вызывает nsvg__cubicBezTo(p, x + w, y + h - ry * (1 - NSVG_KAPPA90), x + w - rx * (1 - NSVG_KAPPA90), y + h, x + w - rx, y + h)
2531     Вызывает nsvg__lineTo(p, x + rx, y + h)
2532     Вызывает nsvg__cubicBezTo(p, x + rx * (1 - NSVG_KAPPA90), y + h, x, y + h - ry * (1 - NSVG_KAPPA90), x, y + h - ry)
2533     Вызывает nsvg__lineTo(p, x, y + ry)
2534     Вызывает nsvg__cubicBezTo(p, x, y + ry * (1 - NSVG_KAPPA90), x + rx * (1 - NSVG_KAPPA90), y, x + rx, y)
2537   Вызывает nsvg__addPath(p, 1)
2539   Вызывает nsvg__addShape(p)
```

<a id="sym-2089063"></a>

## nsvg__parseCircle

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2543 · function

```
void nsvg__parseCircle(NSVGparser * p,const char ** attr)
```

AST · строки 2543–2571

```
2545 Объявляет — float cx = 0.0f;
2546 Объявляет — float cy = 0.0f;
2547 Объявляет — float r = 0.0f;
2548 Объявляет — int i;
2550 Цикл — for (i = 0; attr[i]; i += 2)
2551   Если (!nsvg__parseAttr(p, attr[i], attr[i + 1]))
2552     Если (strcmp(attr[i], "cx") == 0)
2552       Записывает в cx значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigX(p), nsvg__actualWidth(p))
2553     Если (strcmp(attr[i], "cy") == 0)
2553       Записывает в cy значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigY(p), nsvg__actualHeight(p))
2554     Если (strcmp(attr[i], "r") == 0)
2554       Записывает в r значение fabsf(nsvg__parseCoordinate(p, attr[i + 1], 0.0f, nsvg__actualLength(p)))
2558 Если (r > 0.0f)
2559   Вызывает nsvg__resetPath(p)
2561   Вызывает nsvg__moveTo(p, cx + r, cy)
2562   Вызывает nsvg__cubicBezTo(p, cx + r, cy + r * NSVG_KAPPA90, cx + r * NSVG_KAPPA90, cy + r, cx, cy + r)
2563   Вызывает nsvg__cubicBezTo(p, cx - r * NSVG_KAPPA90, cy + r, cx - r, cy + r * NSVG_KAPPA90, cx - r, cy)
2564   Вызывает nsvg__cubicBezTo(p, cx - r, cy - r * NSVG_KAPPA90, cx - r * NSVG_KAPPA90, cy - r, cx, cy - r)
2565   Вызывает nsvg__cubicBezTo(p, cx + r * NSVG_KAPPA90, cy - r, cx + r, cy - r * NSVG_KAPPA90, cx + r, cy)
2567   Вызывает nsvg__addPath(p, 1)
2569   Вызывает nsvg__addShape(p)
```

<a id="sym-2089064"></a>

## nsvg__parseEllipse

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2573 · function

```
void nsvg__parseEllipse(NSVGparser * p,const char ** attr)
```

AST · строки 2573–2604

```
2575 Объявляет — float cx = 0.0f;
2576 Объявляет — float cy = 0.0f;
2577 Объявляет — float rx = 0.0f;
2578 Объявляет — float ry = 0.0f;
2579 Объявляет — int i;
2581 Цикл — for (i = 0; attr[i]; i += 2)
2582   Если (!nsvg__parseAttr(p, attr[i], attr[i + 1]))
2583     Если (strcmp(attr[i], "cx") == 0)
2583       Записывает в cx значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigX(p), nsvg__actualWidth(p))
2584     Если (strcmp(attr[i], "cy") == 0)
2584       Записывает в cy значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigY(p), nsvg__actualHeight(p))
2585     Если (strcmp(attr[i], "rx") == 0)
2585       Записывает в rx значение fabsf(nsvg__parseCoordinate(p, attr[i + 1], 0.0f, nsvg__actualWidth(p)))
2586     Если (strcmp(attr[i], "ry") == 0)
2586       Записывает в ry значение fabsf(nsvg__parseCoordinate(p, attr[i + 1], 0.0f, nsvg__actualHeight(p)))
2590 Если (rx > 0.0f && ry > 0.0f)
2592   Вызывает nsvg__resetPath(p)
2594   Вызывает nsvg__moveTo(p, cx + rx, cy)
2595   Вызывает nsvg__cubicBezTo(p, cx + rx, cy + ry * NSVG_KAPPA90, cx + rx * NSVG_KAPPA90, cy + ry, cx, cy + ry)
2596   Вызывает nsvg__cubicBezTo(p, cx - rx * NSVG_KAPPA90, cy + ry, cx - rx, cy + ry * NSVG_KAPPA90, cx - rx, cy)
2597   Вызывает nsvg__cubicBezTo(p, cx - rx, cy - ry * NSVG_KAPPA90, cx - rx * NSVG_KAPPA90, cy - ry, cx, cy - ry)
2598   Вызывает nsvg__cubicBezTo(p, cx + rx * NSVG_KAPPA90, cy - ry, cx + rx, cy - ry * NSVG_KAPPA90, cx + rx, cy)
2600   Вызывает nsvg__addPath(p, 1)
2602   Вызывает nsvg__addShape(p)
```

<a id="sym-2089065"></a>

## nsvg__parseLine

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2606 · function

```
void nsvg__parseLine(NSVGparser * p,const char ** attr)
```

AST · строки 2606–2631

```
2608 Объявляет — float x1 = 0.0;
2609 Объявляет — float y1 = 0.0;
2610 Объявляет — float x2 = 0.0;
2611 Объявляет — float y2 = 0.0;
2612 Объявляет — int i;
2614 Цикл — for (i = 0; attr[i]; i += 2)
2615   Если (!nsvg__parseAttr(p, attr[i], attr[i + 1]))
2616     Если (strcmp(attr[i], "x1") == 0)
2616       Записывает в x1 значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigX(p), nsvg__actualWidth(p))
2617     Если (strcmp(attr[i], "y1") == 0)
2617       Записывает в y1 значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigY(p), nsvg__actualHeight(p))
2618     Если (strcmp(attr[i], "x2") == 0)
2618       Записывает в x2 значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigX(p), nsvg__actualWidth(p))
2619     Если (strcmp(attr[i], "y2") == 0)
2619       Записывает в y2 значение nsvg__parseCoordinate(p, attr[i + 1], nsvg__actualOrigY(p), nsvg__actualHeight(p))
2623 Вызывает nsvg__resetPath(p)
2625 Вызывает nsvg__moveTo(p, x1, y1)
2626 Вызывает nsvg__lineTo(p, x2, y2)
2628 Вызывает nsvg__addPath(p, 0)
2630 Вызывает nsvg__addShape(p)
```

<a id="sym-2089066"></a>

## nsvg__parsePoly

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2633 · function

```
void nsvg__parsePoly(NSVGparser * p,const char ** attr,int closeFlag)
```

AST · строки 2633–2667

```
2635 Объявляет — int i;
2636 Объявляет — const char* s;
2637 Объявляет — float args[2];
2638 Объявляет — int nargs, npts = 0;
2639 Объявляет — char item[64];
2641 Вызывает nsvg__resetPath(p)
2643 Цикл — for (i = 0; attr[i]; i += 2)
2644   Если (!nsvg__parseAttr(p, attr[i], attr[i + 1]))
2645     Если (strcmp(attr[i], "points") == 0)
2646       Записывает в s значение attr[i + 1]
2647       Записывает в nargs значение 0
2648       Цикл с условием — while (*s)
2649         Записывает в s значение nsvg__getNextPathItem(s, item)
2650         Записывает в args[nargs++] значение (float)nsvg__atof(item)
2651         Если (nargs >= 2)
2652           Если (npts == 0)
2653             Вызывает nsvg__moveTo(p, args[0], args[1])
2654           Иначе
2655             Вызывает nsvg__lineTo(p, args[0], args[1])
2656           Записывает в nargs значение 0
2657           Операция — npts++
2664 Вызывает nsvg__addPath(p, (char)closeFlag)
2666 Вызывает nsvg__addShape(p)
```

<a id="sym-2089067"></a>

## nsvg__parseSVG

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2669 · function

```
void nsvg__parseSVG(NSVGparser * p,const char ** attr)
```

AST · строки 2669–2726

```
2671 Объявляет — int i;
2672 Цикл — for (i = 0; attr[i]; i += 2)
2673   Если (!nsvg__parseAttr(p, attr[i], attr[i + 1]))
2674     Если (strcmp(attr[i], "width") == 0)
2675       Записывает в p->image->width значение nsvg__parseCoordinate(p, attr[i + 1], 0.0f, 0.0f)
2677     Иначе
2677       Если (strcmp(attr[i], "height") == 0)
2678         Записывает в p->image->height значение nsvg__parseCoordinate(p, attr[i + 1], 0.0f, 0.0f)
2680       Иначе
2680         Если (strcmp(attr[i], "viewBox") == 0)
2681           Объявляет — const char* s = attr[i + 1];
2682           Объявляет — char buf[64];
2683           Записывает в s значение nsvg__parseNumber(s, buf, 64)
2684           Записывает в p->viewMinx значение (float)nsvg__atof(buf)
2685           Цикл с условием — while (*s && (nsvg__isspace(*s) || *s == '%' || *s == ','))
2685             Операция — s++
2686           Если (!*s)
2686             Завершает вызов без значения
2687           Записывает в s значение nsvg__parseNumber(s, buf, 64)
2688           Записывает в p->viewMiny значение (float)nsvg__atof(buf)
2689           Цикл с условием — while (*s && (nsvg__isspace(*s) || *s == '%' || *s == ','))
2689             Операция — s++
2690           Если (!*s)
2690             Завершает вызов без значения
2691           Записывает в s значение nsvg__parseNumber(s, buf, 64)
2692           Записывает в p->viewWidth значение (float)nsvg__atof(buf)
2693           Цикл с условием — while (*s && (nsvg__isspace(*s) || *s == '%' || *s == ','))
2693             Операция — s++
2694           Если (!*s)
2694             Завершает вызов без значения
2695           Записывает в s значение nsvg__parseNumber(s, buf, 64)
2696           Записывает в p->viewHeight значение (float)nsvg__atof(buf)
2698         Иначе
2698           Если (strcmp(attr[i], "preserveAspectRatio") == 0)
2699             Если (strstr(attr[i + 1], "none") != 0)
2701               Записывает в p->alignType значение NSVG_ALIGN_NONE
2703             Иначе
2705               Если (strstr(attr[i + 1], "xMin") != 0)
2706                 Записывает в p->alignX значение NSVG_ALIGN_MIN
2707               Иначе
2707                 Если (strstr(attr[i + 1], "xMid") != 0)
2708                   Записывает в p->alignX значение NSVG_ALIGN_MID
2709                 Иначе
2709                   Если (strstr(attr[i + 1], "xMax") != 0)
2710                     Записывает в p->alignX значение NSVG_ALIGN_MAX
2712               Если (strstr(attr[i + 1], "yMin") != 0)
2713                 Записывает в p->alignY значение NSVG_ALIGN_MIN
2714               Иначе
2714                 Если (strstr(attr[i + 1], "yMid") != 0)
2715                   Записывает в p->alignY значение NSVG_ALIGN_MID
2716                 Иначе
2716                   Если (strstr(attr[i + 1], "yMax") != 0)
2717                     Записывает в p->alignY значение NSVG_ALIGN_MAX
2719               Записывает в p->alignType значение NSVG_ALIGN_MEET
2720               Если (strstr(attr[i + 1], "slice") != 0)
2721                 Записывает в p->alignType значение NSVG_ALIGN_SLICE
```

<a id="sym-2089068"></a>

## nsvg__parseGradient

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2728 · function

```
void nsvg__parseGradient(NSVGparser * p,const char ** attr,char type)
```

AST · строки 2728–2810

```
2730 Объявляет — int i;
2731 Объявляет — NSVGgradientData* grad = (NSVGgradientData*)malloc(sizeof(NSVGgradientData));
2732 Если (grad == NULL)
2732   Завершает вызов без значения
2733 Вызывает memset(grad, 0, sizeof(NSVGgradientData))
2734 Записывает в grad->units значение NSVG_OBJECT_SPACE
2735 Записывает в grad->type значение type
2736 Если (grad->type == NSVG_PAINT_LINEAR_GRADIENT)
2737   Записывает в grad->linear.x1 значение nsvg__coord(0.0f, NSVG_UNITS_PERCENT)
2738   Записывает в grad->linear.y1 значение nsvg__coord(0.0f, NSVG_UNITS_PERCENT)
2739   Записывает в grad->linear.x2 значение nsvg__coord(100.0f, NSVG_UNITS_PERCENT)
2740   Записывает в grad->linear.y2 значение nsvg__coord(0.0f, NSVG_UNITS_PERCENT)
2742 Иначе
2742   Если (grad->type == NSVG_PAINT_RADIAL_GRADIENT)
2743     Записывает в grad->radial.cx значение nsvg__coord(50.0f, NSVG_UNITS_PERCENT)
2744     Записывает в grad->radial.cy значение nsvg__coord(50.0f, NSVG_UNITS_PERCENT)
2745     Записывает в grad->radial.r значение nsvg__coord(50.0f, NSVG_UNITS_PERCENT)
2748 Вызывает nsvg__xformIdentity(grad->xform)
2750 Цикл — for (i = 0; attr[i]; i += 2)
2751   Если (strcmp(attr[i], "id") == 0)
2752     Вызывает strncpy(grad->id, attr[i + 1], 63)
2753     Записывает в grad->id[63] значение '\0'
2755   Иначе
2755     Если (!nsvg__parseAttr(p, attr[i], attr[i + 1]))
2756       Если (strcmp(attr[i], "gradientUnits") == 0)
2757         Если (strcmp(attr[i + 1], "objectBoundingBox") == 0)
2758           Записывает в grad->units значение NSVG_OBJECT_SPACE
2759         Иначе
2760           Записывает в grad->units значение NSVG_USER_SPACE
2762       Иначе
2762         Если (strcmp(attr[i], "gradientTransform") == 0)
2763           Вызывает nsvg__parseTransform(grad->xform, attr[i + 1])
2765         Иначе
2765           Если (strcmp(attr[i], "cx") == 0)
2766             Записывает в grad->radial.cx значение nsvg__parseCoordinateRaw(attr[i + 1])
2768           Иначе
2768             Если (strcmp(attr[i], "cy") == 0)
2769               Записывает в grad->radial.cy значение nsvg__parseCoordinateRaw(attr[i + 1])
2771             Иначе
2771               Если (strcmp(attr[i], "r") == 0)
2772                 Записывает в grad->radial.r значение nsvg__parseCoordinateRaw(attr[i + 1])
2774               Иначе
2774                 Если (strcmp(attr[i], "fx") == 0)
2775                   Записывает в grad->radial.fx значение nsvg__parseCoordinateRaw(attr[i + 1])
2777                 Иначе
2777                   Если (strcmp(attr[i], "fy") == 0)
2778                     Записывает в grad->radial.fy значение nsvg__parseCoordinateRaw(attr[i + 1])
2780                   Иначе
2780                     Если (strcmp(attr[i], "x1") == 0)
2781                       Записывает в grad->linear.x1 значение nsvg__parseCoordinateRaw(attr[i + 1])
2783                     Иначе
2783                       Если (strcmp(attr[i], "y1") == 0)
2784                         Записывает в grad->linear.y1 значение nsvg__parseCoordinateRaw(attr[i + 1])
2786                       Иначе
2786                         Если (strcmp(attr[i], "x2") == 0)
2787                           Записывает в grad->linear.x2 значение nsvg__parseCoordinateRaw(attr[i + 1])
2789                         Иначе
2789                           Если (strcmp(attr[i], "y2") == 0)
2790                             Записывает в grad->linear.y2 значение nsvg__parseCoordinateRaw(attr[i + 1])
2792                           Иначе
2792                             Если (strcmp(attr[i], "spreadMethod") == 0)
2793                               Если (strcmp(attr[i + 1], "pad") == 0)
2794                                 Записывает в grad->spread значение NSVG_SPREAD_PAD
2795                               Иначе
2795                                 Если (strcmp(attr[i + 1], "reflect") == 0)
2796                                   Записывает в grad->spread значение NSVG_SPREAD_REFLECT
2797                                 Иначе
2797                                   Если (strcmp(attr[i + 1], "repeat") == 0)
2798                                     Записывает в grad->spread значение NSVG_SPREAD_REPEAT
2800                             Иначе
2800                               Если (strcmp(attr[i], "xlink:href") == 0)
2801                                 Объявляет — const char* href = attr[i + 1];
2802                                 Вызывает strncpy(grad->ref, href + 1, 62)
2803                                 Записывает в grad->ref[62] значение '\0'
2808 Записывает в grad->next значение p->gradients
2809 Записывает в p->gradients значение grad
```

<a id="sym-2089069"></a>

## nsvg__parseGradientStop

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2812 · function

```
void nsvg__parseGradientStop(NSVGparser * p,const char ** attr)
```

AST · строки 2812–2852

```
2814 Объявляет — NSVGattrib* curAttr = nsvg__getAttr(p);
2815 Объявляет — NSVGgradientData* grad = NULL;
2816 Объявляет — NSVGgradientStop* stop = NULL;
2817 Объявляет — int i, idx;
2819 Записывает в curAttr->stopOffset значение 0
2820 Записывает в curAttr->stopColor значение 0
2821 Записывает в curAttr->stopOpacity значение 1.0f
2823 Цикл — for (i = 0; attr[i]; i += 2)
2824   Вызывает nsvg__parseAttr(p, attr[i], attr[i + 1])
2828 Записывает в grad значение p->gradients
2829 Если (grad == NULL)
2829   Завершает вызов без значения
2831 Операция — grad->nstops++
2832 Записывает в grad->stops значение (NSVGgradientStop*)realloc(grad->stops, sizeof(NSVGgradientStop) * grad->nstops)
2833 Если (grad->stops == NULL)
2833   Завершает вызов без значения
2836 Записывает в idx значение grad->nstops - 1
2837 Цикл — for (i = 0; i < grad->nstops - 1; i++)
2838   Если (curAttr->stopOffset < grad->stops[i].offset)
2839     Записывает в idx значение i
2840     Выходит из ближайшего цикла или switch — break;
2843 Если (idx != grad->nstops - 1)
2844   Цикл — for (i = grad->nstops - 1; i > idx; i--)
2845     Записывает в grad->stops[i] значение grad->stops[i - 1]
2848 Записывает в stop значение &grad->stops[idx]
2849 Записывает в stop->color значение curAttr->stopColor
2850 Обновляет stop->color операцией |= с (unsigned int)(curAttr->stopOpacity * 255) << 24
2851 Записывает в stop->offset значение curAttr->stopOffset
```

<a id="sym-2089070"></a>

## nsvg__startElement

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2854 · function

```
void nsvg__startElement(NSVGparser * p,const char * el,const char ** attr)
```

AST · строки 2854–2936

```
2856 Если (p->defsFlag)
2858   Если (!p->parsedDefs)
2861     Если (strcmp(el, "linearGradient") == 0)
2862       Вызывает nsvg__parseGradient(p, attr, NSVG_PAINT_LINEAR_GRADIENT)
2864     Иначе
2864       Если (strcmp(el, "radialGradient") == 0)
2865         Вызывает nsvg__parseGradient(p, attr, NSVG_PAINT_RADIAL_GRADIENT)
2867       Иначе
2867         Если (strcmp(el, "stop") == 0)
2868           Вызывает nsvg__parseGradientStop(p, attr)
2870         Иначе
2870           Если (strcmp(el, "style") == 0)
2871             Записывает в p->styleFlag значение 1
2874   Завершает вызов без значения
2877 Если (strcmp(el, "g") == 0)
2878   Вызывает nsvg__pushAttr(p)
2879   Вызывает nsvg__parseAttribs(p, attr)
2881 Иначе
2881   Если (strcmp(el, "path") == 0)
2882     Если (p->pathFlag)
2883       Завершает вызов без значения
2884     Вызывает nsvg__pushAttr(p)
2885     Вызывает nsvg__parsePath(p, attr)
2886     Вызывает nsvg__popAttr(p)
2888   Иначе
2888     Если (strcmp(el, "rect") == 0)
2889       Вызывает nsvg__pushAttr(p)
2890       Вызывает nsvg__parseRect(p, attr)
2891       Вызывает nsvg__popAttr(p)
2893     Иначе
2893       Если (strcmp(el, "circle") == 0)
2894         Вызывает nsvg__pushAttr(p)
2895         Вызывает nsvg__parseCircle(p, attr)
2896         Вызывает nsvg__popAttr(p)
2898       Иначе
2898         Если (strcmp(el, "ellipse") == 0)
2899           Вызывает nsvg__pushAttr(p)
2900           Вызывает nsvg__parseEllipse(p, attr)
2901           Вызывает nsvg__popAttr(p)
2903         Иначе
2903           Если (strcmp(el, "line") == 0)
2904             Вызывает nsvg__pushAttr(p)
2905             Вызывает nsvg__parseLine(p, attr)
2906             Вызывает nsvg__popAttr(p)
2908           Иначе
2908             Если (strcmp(el, "polyline") == 0)
2909               Вызывает nsvg__pushAttr(p)
2910               Вызывает nsvg__parsePoly(p, attr, 0)
2911               Вызывает nsvg__popAttr(p)
2913             Иначе
2913               Если (strcmp(el, "polygon") == 0)
2914                 Вызывает nsvg__pushAttr(p)
2915                 Вызывает nsvg__parsePoly(p, attr, 1)
2916                 Вызывает nsvg__popAttr(p)
2918               Иначе
2918                 Если (strcmp(el, "linearGradient") == 0)
2919                   Вызывает nsvg__parseGradient(p, attr, NSVG_PAINT_LINEAR_GRADIENT)
2921                 Иначе
2921                   Если (strcmp(el, "radialGradient") == 0)
2922                     Вызывает nsvg__parseGradient(p, attr, NSVG_PAINT_RADIAL_GRADIENT)
2924                   Иначе
2924                     Если (strcmp(el, "stop") == 0)
2925                       Вызывает nsvg__parseGradientStop(p, attr)
2927                     Иначе
2927                       Если (strcmp(el, "defs") == 0)
2928                         Записывает в p->defsFlag значение 1
2930                       Иначе
2930                         Если (strcmp(el, "svg") == 0)
2931                           Вызывает nsvg__parseSVG(p, attr)
2933                         Иначе
2933                           Если (strcmp(el, "style") == 0)
2934                             Записывает в p->styleFlag значение 1
```

<a id="sym-2089071"></a>

## nsvg__endElement

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2938 · function

```
void nsvg__endElement(NSVGparser * p,const char * el)
```

AST · строки 2938–2953

```
2940 Если (strcmp(el, "g") == 0)
2941   Вызывает nsvg__popAttr(p)
2943 Иначе
2943   Если (strcmp(el, "path") == 0)
2944     Записывает в p->pathFlag значение 0
2946   Иначе
2946     Если (strcmp(el, "defs") == 0)
2947       Записывает в p->defsFlag значение 0
2948       Записывает в p->parsedDefs значение true
2950     Иначе
2950       Если (strcmp(el, "style") == 0)
2951         Записывает в p->styleFlag значение 0
```

<a id="sym-2089072"></a>

## nsvg__strndup

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2955 · function

```
char * nsvg__strndup(const char * s,size_t n)
```

AST · строки 2955–2969

```
2957 Объявляет — char* result;
2958 Объявляет — size_t len = strlen(s);
2960 Если (n < len)
2961   Записывает в len значение n
2963 Записывает в result значение (char*)malloc(len + 1)
2964 Если (!result)
2965   Возвращает 0
2967 Записывает в result[len] значение '\0'
2968 Возвращает (char*)memcpy(result, s, len)
```

<a id="sym-2089073"></a>

## nsvg__content

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 2971 · function

```
void nsvg__content(NSVGparser * p,const char * s)
```

AST · строки 2971–3015

```
2973 Если (p->styleFlag)
2975   Объявляет — int state = 0;
2976   Объявляет — int class_count = 0;
2977   Объявляет — const char* start = s;
2978   Цикл с условием — while (*s)
2979     Объявляет — char c = *s;
2980     Если (state == 2)
2981       Если (c == '{')
2982         Записывает в start значение s + 1
2984       Иначе
2984         Если (c == '}')
2985           Объявляет — NSVGstyles* style = p->styles;
2986           Цикл с условием — while (class_count > 0)
2987             Записывает в style->description значение nsvg__strndup(start, (size_t)(s - start))
2988             Записывает в style значение style->next
2989             Операция — --class_count
2991           Записывает в state значение 0
2994     Иначе
2994       Если (nsvg__isspace(c) || c == '{' || c == ',')
2995         Если (state == 1)
2996           Если (*start == '.')
2997             Объявляет — NSVGstyles* next = p->styles;
2998             Записывает в p->styles значение (NSVGstyles*)malloc(sizeof(NSVGstyles))
2999             Записывает в p->styles->description значение NULL
3000             Записывает в p->styles->next значение next
3001             Записывает в p->styles->name значение nsvg__strndup(start, (size_t)(s - start))
3002             Операция — ++class_count
3004           Записывает в start значение s + 1
3005           Записывает в state значение c == ',' ? 0 : 2
3008       Иначе
3008         Если (state == 0)
3009           Записывает в start значение s
3010           Записывает в state значение 1
3012     Операция — s++
```

<a id="sym-2089074"></a>

## nsvg__imageBounds

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3017 · function

```
void nsvg__imageBounds(NSVGparser * p,float * bounds)
```

AST · строки 3017–3035

```
3019 Объявляет — NSVGshape* shape;
3020 Записывает в shape значение p->image->shapes
3021 Если (shape == NULL)
3022   Записывает в bounds[0] значение bounds[1] = bounds[2] = bounds[3] = 0.0
3023   Завершает вызов без значения
3025 Записывает в bounds[0] значение shape->bounds[0]
3026 Записывает в bounds[1] значение shape->bounds[1]
3027 Записывает в bounds[2] значение shape->bounds[2]
3028 Записывает в bounds[3] значение shape->bounds[3]
3029 Цикл — for (shape = shape->next; shape != NULL; shape = shape->next)
3030   Записывает в bounds[0] значение nsvg__minf(bounds[0], shape->bounds[0])
3031   Записывает в bounds[1] значение nsvg__minf(bounds[1], shape->bounds[1])
3032   Записывает в bounds[2] значение nsvg__maxf(bounds[2], shape->bounds[2])
3033   Записывает в bounds[3] значение nsvg__maxf(bounds[3], shape->bounds[3])
```

<a id="sym-2089075"></a>

## nsvg__viewAlign

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3037 · function

```
float nsvg__viewAlign(float content,float container,int type)
```

AST · строки 3037–3045

```
3039 Если (type == NSVG_ALIGN_MIN)
3040   Возвращает 0
3041 Иначе
3041   Если (type == NSVG_ALIGN_MAX)
3042     Возвращает container - content
3044 Возвращает (container - content) * 0.5f
```

<a id="sym-2089076"></a>

## nsvg__scaleGradient

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3047 · function

```
void nsvg__scaleGradient(NSVGgradient * grad,float tx,float ty,float sx,float sy)
```

AST · строки 3047–3055

```
3049 Объявляет — float t[6];
3050 Вызывает nsvg__xformSetTranslation(t, tx, ty)
3051 Вызывает nsvg__xformMultiply(grad->xform, t)
3053 Вызывает nsvg__xformSetScale(t, sx, sy)
3054 Вызывает nsvg__xformMultiply(grad->xform, t)
```

<a id="sym-2089077"></a>

## nsvg__scaleToViewbox

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3057 · function

```
void nsvg__scaleToViewbox(NSVGparser * p,const char * units)
```

AST · строки 3057–3149

```
3059 Объявляет — NSVGshape* shape;
3060 Объявляет — NSVGpath* path;
3061 Объявляет — float tx, ty, sx, sy, us, bounds[4], t[6], avgs;
3062 Объявляет — int i;
3063 Объявляет — float* pt;
3066 Вызывает nsvg__imageBounds(p, bounds)
3068 Если (p->viewWidth == 0)
3069   Если (p->image->width > 0)
3070     Записывает в p->viewWidth значение p->image->width
3072   Иначе
3073     Записывает в p->viewMinx значение bounds[0]
3074     Записывает в p->viewWidth значение bounds[2] - bounds[0]
3077 Если (p->viewHeight == 0)
3078   Если (p->image->height > 0)
3079     Записывает в p->viewHeight значение p->image->height
3081   Иначе
3082     Записывает в p->viewMiny значение bounds[1]
3083     Записывает в p->viewHeight значение bounds[3] - bounds[1]
3086 Если (p->image->width == 0)
3087   Записывает в p->image->width значение p->viewWidth
3088 Если (p->image->height == 0)
3089   Записывает в p->image->height значение p->viewHeight
3091 Записывает в tx значение -p->viewMinx
3092 Записывает в ty значение -p->viewMiny
3093 Записывает в sx значение p->viewWidth > 0 ? p->image->width / p->viewWidth : 0
3094 Записывает в sy значение p->viewHeight > 0 ? p->image->height / p->viewHeight : 0
3096 Записывает в us значение 1.0f / nsvg__convertToPixels(p, nsvg__coord(1.0f, nsvg__parseUnits(units)), 0.0f, 1.0f)
3099 Если (p->alignType == NSVG_ALIGN_MEET)
3101   Записывает в sx значение sy = nsvg__minf(sx, sy)
3102   Обновляет tx операцией += с nsvg__viewAlign(p->viewWidth * sx, p->image->width, p->alignX) / sx
3103   Обновляет ty операцией += с nsvg__viewAlign(p->viewHeight * sy, p->image->height, p->alignY) / sy
3105 Иначе
3105   Если (p->alignType == NSVG_ALIGN_SLICE)
3107     Записывает в sx значение sy = nsvg__maxf(sx, sy)
3108     Обновляет tx операцией += с nsvg__viewAlign(p->viewWidth * sx, p->image->width, p->alignX) / sx
3109     Обновляет ty операцией += с nsvg__viewAlign(p->viewHeight * sy, p->image->height, p->alignY) / sy
3113 Обновляет sx операцией *= с us
3114 Обновляет sy операцией *= с us
3115 Записывает в avgs значение (sx + sy) / 2.0f
3116 Цикл — for (shape = p->image->shapes; shape != NULL; shape = shape->next)
3117   Записывает в shape->bounds[0] значение (shape->bounds[0] + tx) * sx
3118   Записывает в shape->bounds[1] значение (shape->bounds[1] + ty) * sy
3119   Записывает в shape->bounds[2] значение (shape->bounds[2] + tx) * sx
3120   Записывает в shape->bounds[3] значение (shape->bounds[3] + ty) * sy
3121   Цикл — for (path = shape->paths; path != NULL; path = path->next)
3122     Записывает в path->bounds[0] значение (path->bounds[0] + tx) * sx
3123     Записывает в path->bounds[1] значение (path->bounds[1] + ty) * sy
3124     Записывает в path->bounds[2] значение (path->bounds[2] + tx) * sx
3125     Записывает в path->bounds[3] значение (path->bounds[3] + ty) * sy
3126     Цикл — for (i = 0; i < path->npts; i++)
3127       Записывает в pt значение &path->pts[i * 2]
3128       Записывает в pt[0] значение (pt[0] + tx) * sx
3129       Записывает в pt[1] значение (pt[1] + ty) * sy
3133   Если (shape->fill.type == NSVG_PAINT_LINEAR_GRADIENT || shape->fill.type == NSVG_PAINT_RADIAL_GRADIENT)
3134     Вызывает nsvg__scaleGradient(shape->fill.gradient, tx, ty, sx, sy)
3135     Вызывает memcpy(t, shape->fill.gradient->xform, sizeof(float) * 6)
3136     Вызывает nsvg__xformInverse(shape->fill.gradient->xform, t)
3138   Если (shape->stroke.type == NSVG_PAINT_LINEAR_GRADIENT || shape->stroke.type == NSVG_PAINT_RADIAL_GRADIENT)
3139     Вызывает nsvg__scaleGradient(shape->stroke.gradient, tx, ty, sx, sy)
3140     Вызывает memcpy(t, shape->stroke.gradient->xform, sizeof(float) * 6)
3141     Вызывает nsvg__xformInverse(shape->stroke.gradient->xform, t)
3144   Обновляет shape->strokeWidth операцией *= с avgs
3145   Обновляет shape->strokeDashOffset операцией *= с avgs
3146   Цикл — for (i = 0; i < shape->strokeDashCount; i++)
3147     Обновляет shape->strokeDashArray[i] операцией *= с avgs
```

<a id="sym-2089078"></a>

## nsvgParse

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3151 · function

```
NSVGimage * nsvgParse(char * input,const char * units,float dpi)
```

AST · строки 3151–3173

```
3153 Объявляет — NSVGparser* p;
3154 Объявляет — NSVGimage* ret = 0;
3156 Записывает в p значение nsvg__createParser()
3157 Если (p == NULL)
3158   Возвращает NULL
3160 Записывает в p->dpi значение dpi
3162 Вызывает nsvg__parseXML(input, nsvg__startElement, nsvg__endElement, nsvg__content, p)
3165 Вызывает nsvg__scaleToViewbox(p, units)
3167 Записывает в ret значение p->image
3168 Записывает в p->image значение NULL
3170 Вызывает nsvg__deleteParser(p)
3172 Возвращает ret
```

<a id="sym-2089079"></a>

## nsvgParseFromFile

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3175 · function

```
NSVGimage * nsvgParseFromFile(const char * filename,const char * units,float dpi)
```

AST · строки 3175–3202

```
3177 Объявляет — FILE* fp = NULL;
3178 Объявляет — size_t size;
3179 Объявляет — char* data = NULL;
3180 Объявляет — NSVGimage* image = NULL;
3182 Записывает в fp значение fopen(filename, "rb")
3183 Если (!fp)
3183   Переходит к метке — goto error;
3184 Вызывает fseek(fp, 0, SEEK_END)
3185 Записывает в size значение ftell(fp)
3186 Вызывает fseek(fp, 0, SEEK_SET)
3187 Записывает в data значение (char*)malloc(size + 1)
3188 Если (data == NULL)
3188   Переходит к метке — goto error;
3189 Если (fread(data, 1, size, fp) != size)
3189   Переходит к метке — goto error;
3190 Записывает в data[size] значение '\0'
3191 Вызывает fclose(fp)
3192 Записывает в image значение nsvgParse(data, units, dpi)
3193 Вызывает free(data)
3195 Возвращает image
3197 Операция — error: if (fp) fclose(fp);
3199 Если (data)
3199   Вызывает free(data)
3200 Если (image)
3200   Вызывает nsvgDelete(image)
3201 Возвращает NULL
```

<a id="sym-2089080"></a>

## nsvgDuplicatePath

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3204 · function

```
NSVGpath * nsvgDuplicatePath(NSVGpath * p)
```

AST · строки 3204–3232

```
3206 Объявляет — NSVGpath* res = NULL;
3208 Если (p == NULL)
3209   Возвращает NULL
3211 Записывает в res значение (NSVGpath*)malloc(sizeof(NSVGpath))
3212 Если (res == NULL)
3212   Переходит к метке — goto error;
3213 Вызывает memset(res, 0, sizeof(NSVGpath))
3215 Записывает в res->pts значение (float*)malloc(p->npts * 2 * sizeof(float))
3216 Если (res->pts == NULL)
3216   Переходит к метке — goto error;
3217 Вызывает memcpy(res->pts, p->pts, p->npts * sizeof(float) * 2)
3218 Записывает в res->npts значение p->npts
3220 Вызывает memcpy(res->bounds, p->bounds, sizeof(p->bounds))
3222 Записывает в res->closed значение p->closed
3224 Возвращает res
3226 Операция — error: if (res != NULL) { free(res->pts); free(res); }
3231 Возвращает NULL
```

<a id="sym-2089081"></a>

## nsvgDelete

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3234 · function

```
void nsvgDelete(NSVGimage * image)
```

AST · строки 3234–3248

```
3236 Объявляет — NSVGshape* snext, * shape;
3237 Если (image == NULL)
3237   Завершает вызов без значения
3238 Записывает в shape значение image->shapes
3239 Цикл с условием — while (shape != NULL)
3240   Записывает в snext значение shape->next
3241   Вызывает nsvg__deletePaths(shape->paths)
3242   Вызывает nsvg__deletePaint(&shape->fill)
3243   Вызывает nsvg__deletePaint(&shape->stroke)
3244   Вызывает free(shape)
3245   Записывает в shape значение snext
3247 Вызывает free(image)
```

<a id="sym-2089082"></a>

## nsvgParseTransform

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 3250 · function

```
void nsvgParseTransform(float * xform,const char * str)
```

Передаёт управление nsvg__parseTransform с аргументами xform, str. Сам вызов записан как отдельная инструкция.

AST · строки 3250–3253

```
3252 Вызывает nsvg__parseTransform(xform, str)
```

<a id="sym-2089083"></a>

## nsvgCreateRasterizer

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 63 · prototype

```
NSVG_EXPORT NSVGrasterizer * nsvgCreateRasterizer()
```

Комментарий исходника

```
Allocated rasterizer context.
```

<a id="sym-2089084"></a>

## nsvgRasterize

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 74 · prototype

```
NSVG_EXPORT void nsvgRasterize(NSVGrasterizer * r,NSVGimage * image,float tx,float ty,float scale,unsigned char * dst,int w,int h,int stride)
```

Комментарий исходника

```
Rasterizes SVG image, returns RGBA image (non-premultiplied alpha)
r - pointer to rasterizer context
image - pointer to image to rasterize
tx,ty - image offset (applied after scaling)
scale - image scale
dst - pointer to destination image data, 4 bytes per pixel (RGBA)
w - width of the image to render
h - height of the image to render
stride - number of bytes per scaleline in the destination buffer
```

<a id="sym-2089085"></a>

## nsvgRasterizeFull

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 77 · prototype

```
NSVG_EXPORT void nsvgRasterizeFull(NSVGrasterizer * r,NSVGimage * image,float tx,float ty,float scalex,float scaley,unsigned char * dst,int w,int h,int stride)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1485](symbols-2090.md#sym-2089128)

<a id="sym-2089086"></a>

## nsvgDeleteRasterizer

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 82 · prototype

```
NSVG_EXPORT void nsvgDeleteRasterizer(NSVGrasterizer *)
```

Комментарий исходника

```
Deletes rasterizer context.
```

<a id="sym-2089087"></a>

## nsvgCreateRasterizer

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 165 · function

```
NSVGrasterizer * nsvgCreateRasterizer()
```

AST · строки 165–179

```
167 Объявляет — NSVGrasterizer* r = (NSVGrasterizer*)malloc(sizeof(NSVGrasterizer));
168 Если (r == NULL)
168   Переходит к метке — goto error;
169 Вызывает memset(r, 0, sizeof(NSVGrasterizer))
171 Записывает в r->tessTol значение 0.25f
172 Записывает в r->distTol значение 0.01f
174 Возвращает r
176 Операция — error: nsvgDeleteRasterizer(r);
178 Возвращает NULL
```

<a id="sym-2089088"></a>

## nsvgDeleteRasterizer

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 181 · function

```
void nsvgDeleteRasterizer(NSVGrasterizer * r)
```

AST · строки 181–200

```
183 Объявляет — NSVGmemPage* p;
185 Если (r == NULL)
185   Завершает вызов без значения
187 Записывает в p значение r->pages
188 Цикл с условием — while (p != NULL)
189   Объявляет — NSVGmemPage* next = p->next;
190   Вызывает free(p)
191   Записывает в p значение next
194 Если (r->edges)
194   Вызывает free(r->edges)
195 Если (r->points)
195   Вызывает free(r->points)
196 Если (r->points2)
196   Вызывает free(r->points2)
197 Если (r->scanline)
197   Вызывает free(r->scanline)
199 Вызывает free(r)
```

<a id="sym-2089089"></a>

## nsvg__nextPage

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 202 · function

```
NSVGmemPage * nsvg__nextPage(NSVGrasterizer * r,NSVGmemPage * cur)
```

AST · строки 202–223

```
204 Объявляет — NSVGmemPage* newp;
207 Если (cur != NULL && cur->next != NULL)
208   Возвращает cur->next
212 Записывает в newp значение (NSVGmemPage*)malloc(sizeof(NSVGmemPage))
213 Если (newp == NULL)
213   Возвращает NULL
214 Вызывает memset(newp, 0, sizeof(NSVGmemPage))
217 Если (cur != NULL)
218   Записывает в cur->next значение newp
219 Иначе
220   Записывает в r->pages значение newp
222 Возвращает newp
```

<a id="sym-2089090"></a>

## nsvg__resetPool

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 225 · function

```
void nsvg__resetPool(NSVGrasterizer * r)
```

AST · строки 225–233

```
227 Объявляет — NSVGmemPage* p = r->pages;
228 Цикл с условием — while (p != NULL)
229   Записывает в p->size значение 0
230   Записывает в p значение p->next
232 Записывает в r->curpage значение r->pages
```

<a id="sym-2089091"></a>

## nsvg__alloc

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 235 · function

```
unsigned char * nsvg__alloc(NSVGrasterizer * r,int size)
```

AST · строки 235–245

```
237 Объявляет — unsigned char* buf;
238 Если (size > NSVG__MEMPAGE_SIZE)
238   Возвращает NULL
239 Если (r->curpage == NULL || r->curpage->size + size > NSVG__MEMPAGE_SIZE)
240   Записывает в r->curpage значение nsvg__nextPage(r, r->curpage)
242 Записывает в buf значение &r->curpage->mem[r->curpage->size]
243 Обновляет r->curpage->size операцией += с size
244 Возвращает buf
```

<a id="sym-2089092"></a>

## nsvg__ptEquals

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 247 · function

```
int nsvg__ptEquals(float x1,float y1,float x2,float y2,float tol)
```

AST · строки 247–252

```
249 Объявляет — float dx = x2 - x1;
250 Объявляет — float dy = y2 - y1;
251 Возвращает dx * dx + dy * dy < tol* tol
```

<a id="sym-2089093"></a>

## nsvg__addPathPoint

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 254 · function

```
void nsvg__addPathPoint(NSVGrasterizer * r,float x,float y,int flags)
```

AST · строки 254–277

```
256 Объявляет — NSVGpoint* pt;
258 Если (r->npoints > 0)
259   Записывает в pt значение &r->points[r->npoints - 1]
260   Если (nsvg__ptEquals(pt->x, pt->y, x, y, r->distTol))
261     Записывает в pt->flags значение (unsigned char)(pt->flags | flags)
262     Завершает вызов без значения
266 Если (r->npoints + 1 > r->cpoints)
267   Записывает в r->cpoints значение r->cpoints > 0 ? r->cpoints * 2 : 64
268   Записывает в r->points значение (NSVGpoint*)realloc(r->points, sizeof(NSVGpoint) * r->cpoints)
269   Если (r->points == NULL)
269     Завершает вызов без значения
272 Записывает в pt значение &r->points[r->npoints]
273 Записывает в pt->x значение x
274 Записывает в pt->y значение y
275 Записывает в pt->flags значение (unsigned char)flags
276 Операция — r->npoints++
```

<a id="sym-2089094"></a>

## nsvg__appendPathPoint

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 279 · function

```
void nsvg__appendPathPoint(NSVGrasterizer * r,NSVGpoint pt)
```

AST · строки 279–288

```
281 Если (r->npoints + 1 > r->cpoints)
282   Записывает в r->cpoints значение r->cpoints > 0 ? r->cpoints * 2 : 64
283   Записывает в r->points значение (NSVGpoint*)realloc(r->points, sizeof(NSVGpoint) * r->cpoints)
284   Если (r->points == NULL)
284     Завершает вызов без значения
286 Записывает в r->points[r->npoints] значение pt
287 Операция — r->npoints++
```

<a id="sym-2089095"></a>

## nsvg__duplicatePoints

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 290 · function

```
void nsvg__duplicatePoints(NSVGrasterizer * r)
```

AST · строки 290–300

```
292 Если (r->npoints > r->cpoints2)
293   Записывает в r->cpoints2 значение r->npoints
294   Записывает в r->points2 значение (NSVGpoint*)realloc(r->points2, sizeof(NSVGpoint) * r->cpoints2)
295   Если (r->points2 == NULL)
295     Завершает вызов без значения
298 Вызывает memcpy(r->points2, r->points, sizeof(NSVGpoint) * r->npoints)
299 Записывает в r->npoints2 значение r->npoints
```

<a id="sym-2089096"></a>

## nsvg__addEdge

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 302 · function

```
void nsvg__addEdge(NSVGrasterizer * r,float x0,float y0,float x1,float y1)
```

AST · строки 302–333

```
304 Объявляет — NSVGedge* e;
307 Если (y0 == y1)
308   Завершает вызов без значения
310 Если (r->nedges + 1 > r->cedges)
311   Записывает в r->cedges значение r->cedges > 0 ? r->cedges * 2 : 64
312   Записывает в r->edges значение (NSVGedge*)realloc(r->edges, sizeof(NSVGedge) * r->cedges)
313   Если (r->edges == NULL)
313     Завершает вызов без значения
316 Записывает в e значение &r->edges[r->nedges]
317 Операция — r->nedges++
319 Если (y0 < y1)
320   Записывает в e->x0 значение x0
321   Записывает в e->y0 значение y0
322   Записывает в e->x1 значение x1
323   Записывает в e->y1 значение y1
324   Записывает в e->dir значение 1
326 Иначе
327   Записывает в e->x0 значение x1
328   Записывает в e->y0 значение y1
329   Записывает в e->x1 значение x0
330   Записывает в e->y1 значение y0
331   Записывает в e->dir значение -1
```

<a id="sym-2089097"></a>

## nsvg__normalize

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 335 · function

```
float nsvg__normalize(float * x,float * y)
```

AST · строки 335–344

```
337 Объявляет — float d = sqrtf((*x) * (*x) + (*y) * (*y));
338 Если (d > 1e-6f)
339   Объявляет — float id = 1.0f / d;
340   Обновляет *x операцией *= с id
341   Обновляет *y операцией *= с id
343 Возвращает d
```

<a id="sym-2089098"></a>

## nsvg__absf

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 346 · function

```
float nsvg__absf(float x)
```

AST · строки 346–346

```
346 Возвращает x < 0 ? -x : x
```

<a id="sym-2089099"></a>

## nsvg__flattenCubicBez

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 348 · function

```
void nsvg__flattenCubicBez(NSVGrasterizer * r,float x1,float y1,float x2,float y2,float x3,float y3,float x4,float y4,int level,int type)
```

AST · строки 348–384

```
353 Объявляет — float x12, y12, x23, y23, x34, y34, x123, y123, x234, y234, x1234, y1234;
354 Объявляет — float dx, dy, d2, d3;
356 Если (level > 10)
356   Завершает вызов без значения
358 Записывает в x12 значение (x1 + x2) * 0.5f
359 Записывает в y12 значение (y1 + y2) * 0.5f
360 Записывает в x23 значение (x2 + x3) * 0.5f
361 Записывает в y23 значение (y2 + y3) * 0.5f
362 Записывает в x34 значение (x3 + x4) * 0.5f
363 Записывает в y34 значение (y3 + y4) * 0.5f
364 Записывает в x123 значение (x12 + x23) * 0.5f
365 Записывает в y123 значение (y12 + y23) * 0.5f
367 Записывает в dx значение x4 - x1
368 Записывает в dy значение y4 - y1
369 Записывает в d2 значение nsvg__absf(((x2 - x4) * dy - (y2 - y4) * dx))
370 Записывает в d3 значение nsvg__absf(((x3 - x4) * dy - (y3 - y4) * dx))
372 Если ((d2 + d3) * (d2 + d3) < r->tessTol * (dx * dx + dy * dy))
373   Вызывает nsvg__addPathPoint(r, x4, y4, type)
374   Завершает вызов без значения
377 Записывает в x234 значение (x23 + x34) * 0.5f
378 Записывает в y234 значение (y23 + y34) * 0.5f
379 Записывает в x1234 значение (x123 + x234) * 0.5f
380 Записывает в y1234 значение (y123 + y234) * 0.5f
382 Вызывает nsvg__flattenCubicBez(r, x1, y1, x12, y12, x123, y123, x1234, y1234, level + 1, 0)
383 Вызывает nsvg__flattenCubicBez(r, x1234, y1234, x234, y234, x34, y34, x4, y4, level + 1, type)
```

<a id="sym-2089100"></a>

## nsvg__flattenShape

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 386 · function

```
void nsvg__flattenShape(NSVGrasterizer * r,NSVGshape * shape,float scalex,float scaley)
```

AST · строки 386–405

```
388 Объявляет — int i, j;
389 Объявляет — NSVGpath* path;
391 Цикл — for (path = shape->paths; path != NULL; path = path->next)
392   Записывает в r->npoints значение 0
394   Вызывает nsvg__addPathPoint(r, path->pts[0] * scalex, path->pts[1] * scaley, 0)
395   Цикл — for (i = 0; i < path->npts - 1; i += 3)
396     Объявляет — float* p = &path->pts[i * 2];
397     Вызывает nsvg__flattenCubicBez(r, p[0] * scalex, p[1] * scaley, p[2] * scalex, p[3] * scaley, p[4] * scalex, p[5] * scaley, p[6] * scalex, p[7] * scaley, 0, 0)
400   Вызывает nsvg__addPathPoint(r, path->pts[0] * scalex, path->pts[1] * scaley, 0)
402   Цикл — for (i = 0, j = r->npoints - 1; i < r->npoints; j = i++)
403     Вызывает nsvg__addEdge(r, r->points[j].x, r->points[j].y, r->points[i].x, r->points[i].y)
```

<a id="sym-2089101"></a>

## nsvg__initClosed

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 414 · function

```
void nsvg__initClosed(NSVGpoint * left,NSVGpoint * right,NSVGpoint * p0,NSVGpoint * p1,float lineWidth)
```

AST · строки 414–426

```
416 Объявляет — float w = lineWidth * 0.5f;
417 Объявляет — float dx = p1->x - p0->x;
418 Объявляет — float dy = p1->y - p0->y;
419 Объявляет — float len = nsvg__normalize(&dx, &dy);
420 Объявляет — float px = p0->x + dx * len * 0.5f, py = p0->y + dy * len * 0.5f;
421 Объявляет — float dlx = dy, dly = -dx;
422 Объявляет — float lx = px - dlx * w, ly = py - dly * w;
423 Объявляет — float rx = px + dlx * w, ry = py + dly * w;
424 Записывает в left->x значение lx
424 Записывает в left->y значение ly
425 Записывает в right->x значение rx
425 Записывает в right->y значение ry
```

<a id="sym-2089102"></a>

## nsvg__buttCap

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 428 · function

```
void nsvg__buttCap(NSVGrasterizer * r,NSVGpoint * left,NSVGpoint * right,NSVGpoint * p,float dx,float dy,float lineWidth,int connect)
```

AST · строки 428–444

```
430 Объявляет — float w = lineWidth * 0.5f;
431 Объявляет — float px = p->x, py = p->y;
432 Объявляет — float dlx = dy, dly = -dx;
433 Объявляет — float lx = px - dlx * w, ly = py - dly * w;
434 Объявляет — float rx = px + dlx * w, ry = py + dly * w;
436 Вызывает nsvg__addEdge(r, lx, ly, rx, ry)
438 Если (connect)
439   Вызывает nsvg__addEdge(r, left->x, left->y, lx, ly)
440   Вызывает nsvg__addEdge(r, rx, ry, right->x, right->y)
442 Записывает в left->x значение lx
442 Записывает в left->y значение ly
443 Записывает в right->x значение rx
443 Записывает в right->y значение ry
```

<a id="sym-2089103"></a>

## nsvg__squareCap

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 446 · function

```
void nsvg__squareCap(NSVGrasterizer * r,NSVGpoint * left,NSVGpoint * right,NSVGpoint * p,float dx,float dy,float lineWidth,int connect)
```

AST · строки 446–462

```
448 Объявляет — float w = lineWidth * 0.5f;
449 Объявляет — float px = p->x - dx * w, py = p->y - dy * w;
450 Объявляет — float dlx = dy, dly = -dx;
451 Объявляет — float lx = px - dlx * w, ly = py - dly * w;
452 Объявляет — float rx = px + dlx * w, ry = py + dly * w;
454 Вызывает nsvg__addEdge(r, lx, ly, rx, ry)
456 Если (connect)
457   Вызывает nsvg__addEdge(r, left->x, left->y, lx, ly)
458   Вызывает nsvg__addEdge(r, rx, ry, right->x, right->y)
460 Записывает в left->x значение lx
460 Записывает в left->y значение ly
461 Записывает в right->x значение rx
461 Записывает в right->y значение ry
```

<a id="sym-2089104"></a>

## nsvg__roundCap

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 468 · function

```
void nsvg__roundCap(NSVGrasterizer * r,NSVGpoint * left,NSVGpoint * right,NSVGpoint * p,float dx,float dy,float lineWidth,int ncap,int connect)
```

AST · строки 468–503

```
470 Объявляет — int i;
471 Объявляет — float w = lineWidth * 0.5f;
472 Объявляет — float px = p->x, py = p->y;
473 Объявляет — float dlx = dy, dly = -dx;
474 Объявляет — float lx = 0, ly = 0, rx = 0, ry = 0, prevx = 0, prevy = 0;
476 Цикл — for (i = 0; i < ncap; i++)
477   Объявляет — float a = (float)i / (float)(ncap - 1) * NSVG_PI;
478   Объявляет — float ax = cosf(a) * w, ay = sinf(a) * w;
479   Объявляет — float x = px - dlx * ax - dx * ay;
480   Объявляет — float y = py - dly * ax - dy * ay;
482   Если (i > 0)
483     Вызывает nsvg__addEdge(r, prevx, prevy, x, y)
485   Записывает в prevx значение x
486   Записывает в prevy значение y
488   Если (i == 0)
489     Записывает в lx значение x
489     Записывает в ly значение y
491   Иначе
491     Если (i == ncap - 1)
492       Записывает в rx значение x
492       Записывает в ry значение y
496 Если (connect)
497   Вызывает nsvg__addEdge(r, left->x, left->y, lx, ly)
498   Вызывает nsvg__addEdge(r, rx, ry, right->x, right->y)
501 Записывает в left->x значение lx
501 Записывает в left->y значение ly
502 Записывает в right->x значение rx
502 Записывает в right->y значение ry
```

<a id="sym-2089105"></a>

## nsvg__bevelJoin

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 505 · function

```
void nsvg__bevelJoin(NSVGrasterizer * r,NSVGpoint * left,NSVGpoint * right,NSVGpoint * p0,NSVGpoint * p1,float lineWidth)
```

AST · строки 505–523

```
507 Объявляет — float w = lineWidth * 0.5f;
508 Объявляет — float dlx0 = p0->dy, dly0 = -p0->dx;
509 Объявляет — float dlx1 = p1->dy, dly1 = -p1->dx;
510 Объявляет — float lx0 = p1->x - (dlx0 * w), ly0 = p1->y - (dly0 * w);
511 Объявляет — float rx0 = p1->x + (dlx0 * w), ry0 = p1->y + (dly0 * w);
512 Объявляет — float lx1 = p1->x - (dlx1 * w), ly1 = p1->y - (dly1 * w);
513 Объявляет — float rx1 = p1->x + (dlx1 * w), ry1 = p1->y + (dly1 * w);
515 Вызывает nsvg__addEdge(r, lx0, ly0, left->x, left->y)
516 Вызывает nsvg__addEdge(r, lx1, ly1, lx0, ly0)
518 Вызывает nsvg__addEdge(r, right->x, right->y, rx0, ry0)
519 Вызывает nsvg__addEdge(r, rx0, ry0, rx1, ry1)
521 Записывает в left->x значение lx1
521 Записывает в left->y значение ly1
522 Записывает в right->x значение rx1
522 Записывает в right->y значение ry1
```

<a id="sym-2089106"></a>

## nsvg__miterJoin

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 525 · function

```
void nsvg__miterJoin(NSVGrasterizer * r,NSVGpoint * left,NSVGpoint * right,NSVGpoint * p0,NSVGpoint * p1,float lineWidth)
```

AST · строки 525–560

```
527 Объявляет — float w = lineWidth * 0.5f;
528 Объявляет — float dlx0 = p0->dy, dly0 = -p0->dx;
529 Объявляет — float dlx1 = p1->dy, dly1 = -p1->dx;
530 Объявляет — float lx0, rx0, lx1, rx1;
531 Объявляет — float ly0, ry0, ly1, ry1;
533 Если (p1->flags & NSVG_PT_LEFT)
534   Записывает в lx0 значение lx1 = p1->x - p1->dmx * w
535   Записывает в ly0 значение ly1 = p1->y - p1->dmy * w
536   Вызывает nsvg__addEdge(r, lx1, ly1, left->x, left->y)
538   Записывает в rx0 значение p1->x + (dlx0 * w)
539   Записывает в ry0 значение p1->y + (dly0 * w)
540   Записывает в rx1 значение p1->x + (dlx1 * w)
541   Записывает в ry1 значение p1->y + (dly1 * w)
542   Вызывает nsvg__addEdge(r, right->x, right->y, rx0, ry0)
543   Вызывает nsvg__addEdge(r, rx0, ry0, rx1, ry1)
545 Иначе
546   Записывает в lx0 значение p1->x - (dlx0 * w)
547   Записывает в ly0 значение p1->y - (dly0 * w)
548   Записывает в lx1 значение p1->x - (dlx1 * w)
549   Записывает в ly1 значение p1->y - (dly1 * w)
550   Вызывает nsvg__addEdge(r, lx0, ly0, left->x, left->y)
551   Вызывает nsvg__addEdge(r, lx1, ly1, lx0, ly0)
553   Записывает в rx0 значение rx1 = p1->x + p1->dmx * w
554   Записывает в ry0 значение ry1 = p1->y + p1->dmy * w
555   Вызывает nsvg__addEdge(r, right->x, right->y, rx1, ry1)
558 Записывает в left->x значение lx1
558 Записывает в left->y значение ly1
559 Записывает в right->x значение rx1
559 Записывает в right->y значение ry1
```

<a id="sym-2089107"></a>

## nsvg__roundJoin

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 562 · function

```
void nsvg__roundJoin(NSVGrasterizer * r,NSVGpoint * left,NSVGpoint * right,NSVGpoint * p0,NSVGpoint * p1,float lineWidth,int ncap)
```

AST · строки 562–601

```
564 Объявляет — int i, n;
565 Объявляет — float w = lineWidth * 0.5f;
566 Объявляет — float dlx0 = p0->dy, dly0 = -p0->dx;
567 Объявляет — float dlx1 = p1->dy, dly1 = -p1->dx;
568 Объявляет — float a0 = atan2f(dly0, dlx0);
569 Объявляет — float a1 = atan2f(dly1, dlx1);
570 Объявляет — float da = a1 - a0;
571 Объявляет — float lx, ly, rx, ry;
573 Если (da < NSVG_PI)
573   Обновляет da операцией += с NSVG_PI * 2
574 Если (da > NSVG_PI)
574   Обновляет da операцией -= с NSVG_PI * 2
576 Записывает в n значение (int)ceilf((nsvg__absf(da) / NSVG_PI) * (float)ncap)
577 Если (n < 2)
577   Записывает в n значение 2
578 Если (n > ncap)
578   Записывает в n значение ncap
580 Записывает в lx значение left->x
581 Записывает в ly значение left->y
582 Записывает в rx значение right->x
583 Записывает в ry значение right->y
585 Цикл — for (i = 0; i < n; i++)
586   Объявляет — float u = (float)i / (float)(n - 1);
587   Объявляет — float a = a0 + u * da;
588   Объявляет — float ax = cosf(a) * w, ay = sinf(a) * w;
589   Объявляет — float lx1 = p1->x - ax, ly1 = p1->y - ay;
590   Объявляет — float rx1 = p1->x + ax, ry1 = p1->y + ay;
592   Вызывает nsvg__addEdge(r, lx1, ly1, lx, ly)
593   Вызывает nsvg__addEdge(r, rx, ry, rx1, ry1)
595   Записывает в lx значение lx1
595   Записывает в ly значение ly1
596   Записывает в rx значение rx1
596   Записывает в ry значение ry1
599 Записывает в left->x значение lx
599 Записывает в left->y значение ly
600 Записывает в right->x значение rx
600 Записывает в right->y значение ry
```

<a id="sym-2089108"></a>

## nsvg__straightJoin

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 603 · function

```
void nsvg__straightJoin(NSVGrasterizer * r,NSVGpoint * left,NSVGpoint * right,NSVGpoint * p1,float lineWidth)
```

AST · строки 603–614

```
605 Объявляет — float w = lineWidth * 0.5f;
606 Объявляет — float lx = p1->x - (p1->dmx * w), ly = p1->y - (p1->dmy * w);
607 Объявляет — float rx = p1->x + (p1->dmx * w), ry = p1->y + (p1->dmy * w);
609 Вызывает nsvg__addEdge(r, lx, ly, left->x, left->y)
610 Вызывает nsvg__addEdge(r, right->x, right->y, rx, ry)
612 Записывает в left->x значение lx
612 Записывает в left->y значение ly
613 Записывает в right->x значение rx
613 Записывает в right->y значение ry
```

<a id="sym-2089109"></a>

## nsvg__curveDivs

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 616 · function

```
int nsvg__curveDivs(float r,float arc,float tol)
```

AST · строки 616–622

```
618 Объявляет — float da = acosf(r / (r + tol)) * 2.0f;
619 Объявляет — int divs = (int)ceilf(arc / da);
620 Если (divs < 2)
620   Записывает в divs значение 2
621 Возвращает divs
```

<a id="sym-2089110"></a>

## nsvg__expandStroke

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 624 · function

```
void nsvg__expandStroke(NSVGrasterizer * r,NSVGpoint * points,int npoints,int closed,int lineJoin,int lineCap,float lineWidth)
```

AST · строки 624–697

```
626 Объявляет — int ncap = nsvg__curveDivs(lineWidth * 0.5f, NSVG_PI, r->tessTol);
627 Объявляет — NSVGpoint left = { 0,0,0,0,0,0,0,0 }, right = { 0,0,0,0,0,0,0,0 }, firstLeft = { 0,0,0,0,0,0,0,0 }, firstRight = { 0,0,0,0,0,0,0,0 };
628 Объявляет — NSVGpoint* p0, * p1;
629 Объявляет — int j, s, e;
632 Если (closed)
634   Записывает в p0 значение &points[npoints - 1]
635   Записывает в p1 значение &points[0]
636   Записывает в s значение 0
637   Записывает в e значение npoints
639 Иначе
641   Записывает в p0 значение &points[0]
642   Записывает в p1 значение &points[1]
643   Записывает в s значение 1
644   Записывает в e значение npoints - 1
647 Если (closed)
648   Вызывает nsvg__initClosed(&left, &right, p0, p1, lineWidth)
649   Записывает в firstLeft значение left
650   Записывает в firstRight значение right
652 Иначе
654   Объявляет — float dx = p1->x - p0->x;
655   Объявляет — float dy = p1->y - p0->y;
656   Вызывает nsvg__normalize(&dx, &dy)
657   Если (lineCap == NSVG_CAP_BUTT)
658     Вызывает nsvg__buttCap(r, &left, &right, p0, dx, dy, lineWidth, 0)
659   Иначе
659     Если (lineCap == NSVG_CAP_SQUARE)
660       Вызывает nsvg__squareCap(r, &left, &right, p0, dx, dy, lineWidth, 0)
661     Иначе
661       Если (lineCap == NSVG_CAP_ROUND)
662         Вызывает nsvg__roundCap(r, &left, &right, p0, dx, dy, lineWidth, ncap, 0)
665 Цикл — for (j = s; j < e; ++j)
666   Если (p1->flags & NSVG_PT_CORNER)
667     Если (lineJoin == NSVG_JOIN_ROUND)
668       Вызывает nsvg__roundJoin(r, &left, &right, p0, p1, lineWidth, ncap)
669     Иначе
669       Если (lineJoin == NSVG_JOIN_BEVEL || (p1->flags & NSVG_PT_BEVEL))
670         Вызывает nsvg__bevelJoin(r, &left, &right, p0, p1, lineWidth)
671       Иначе
672         Вызывает nsvg__miterJoin(r, &left, &right, p0, p1, lineWidth)
674   Иначе
675     Вызывает nsvg__straightJoin(r, &left, &right, p1, lineWidth)
677   Записывает в p0 значение p1++
680 Если (closed)
682   Вызывает nsvg__addEdge(r, firstLeft.x, firstLeft.y, left.x, left.y)
683   Вызывает nsvg__addEdge(r, right.x, right.y, firstRight.x, firstRight.y)
685 Иначе
687   Объявляет — float dx = p1->x - p0->x;
688   Объявляет — float dy = p1->y - p0->y;
689   Вызывает nsvg__normalize(&dx, &dy)
690   Если (lineCap == NSVG_CAP_BUTT)
691     Вызывает nsvg__buttCap(r, &right, &left, p1, -dx, -dy, lineWidth, 1)
692   Иначе
692     Если (lineCap == NSVG_CAP_SQUARE)
693       Вызывает nsvg__squareCap(r, &right, &left, p1, -dx, -dy, lineWidth, 1)
694     Иначе
694       Если (lineCap == NSVG_CAP_ROUND)
695         Вызывает nsvg__roundCap(r, &right, &left, p1, -dx, -dy, lineWidth, ncap, 1)
```

<a id="sym-2089111"></a>

## nsvg__prepareStroke

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 699 · function

```
void nsvg__prepareStroke(NSVGrasterizer * r,float miterLimit,int lineJoin)
```

AST · строки 699–754

```
701 Объявляет — int i, j;
702 Объявляет — NSVGpoint* p0, * p1;
704 Записывает в p0 значение &r->points[r->npoints - 1]
705 Записывает в p1 значение &r->points[0]
706 Цикл — for (i = 0; i < r->npoints; i++)
708   Записывает в p0->dx значение p1->x - p0->x
709   Записывает в p0->dy значение p1->y - p0->y
710   Записывает в p0->len значение nsvg__normalize(&p0->dx, &p0->dy)
712   Записывает в p0 значение p1++
716 Записывает в p0 значение &r->points[r->npoints - 1]
717 Записывает в p1 значение &r->points[0]
718 Цикл — for (j = 0; j < r->npoints; j++)
719   Объявляет — float dlx0, dly0, dlx1, dly1, dmr2, cross;
720   Записывает в dlx0 значение p0->dy
721   Записывает в dly0 значение -p0->dx
722   Записывает в dlx1 значение p1->dy
723   Записывает в dly1 значение -p1->dx
725   Записывает в p1->dmx значение (dlx0 + dlx1) * 0.5f
726   Записывает в p1->dmy значение (dly0 + dly1) * 0.5f
727   Записывает в dmr2 значение p1->dmx * p1->dmx + p1->dmy * p1->dmy
728   Если (dmr2 > 0.000001f)
729     Объявляет — float s2 = 1.0f / dmr2;
730     Если (s2 > 600.0f)
731       Записывает в s2 значение 600.0f
733     Обновляет p1->dmx операцией *= с s2
734     Обновляет p1->dmy операцией *= с s2
738   Записывает в p1->flags значение (p1->flags & NSVG_PT_CORNER) ? NSVG_PT_CORNER : 0
741   Записывает в cross значение p1->dx * p0->dy - p0->dx * p1->dy
742   Если (cross > 0.0f)
743     Обновляет p1->flags операцией |= с NSVG_PT_LEFT
746   Если (p1->flags & NSVG_PT_CORNER)
747     Если ((dmr2 * miterLimit * miterLimit) < 1.0f || lineJoin == NSVG_JOIN_BEVEL || lineJoin == NSVG_JOIN_ROUND)
748       Обновляет p1->flags операцией |= с NSVG_PT_BEVEL
752   Записывает в p0 значение p1++
```

<a id="sym-2089112"></a>

## nsvg__flattenShapeStroke

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 756 · function

```
void nsvg__flattenShapeStroke(NSVGrasterizer * r,NSVGshape * shape,float scalex,float scaley)
```

AST · строки 756–865

```
758 Объявляет — int i, j, closed;
759 Объявляет — NSVGpath* path;
760 Объявляет — NSVGpoint* p0, * p1;
761 Объявляет — float miterLimit = shape->miterLimit;
762 Объявляет — int lineJoin = shape->strokeLineJoin;
763 Объявляет — int lineCap = shape->strokeLineCap;
764 Объявляет — float lineWidth = shape->strokeWidth * (scalex + scaley) * 0.5f;
766 Цикл — for (path = shape->paths; path != NULL; path = path->next)
768   Записывает в r->npoints значение 0
769   Вызывает nsvg__addPathPoint(r, path->pts[0] * scalex, path->pts[1] * scaley, NSVG_PT_CORNER)
770   Цикл — for (i = 0; i < path->npts - 1; i += 3)
771     Объявляет — float* p = &path->pts[i * 2];
772     Вызывает nsvg__flattenCubicBez(r, p[0] * scalex, p[1] * scaley, p[2] * scalex, p[3] * scaley, p[4] * scalex, p[5] * scaley, p[6] * scalex, p[7] * scaley, 0, NSVG_PT_CORNER)
774   Если (r->npoints < 2)
775     Переходит к следующей итерации — continue;
777   Записывает в closed значение path->closed
780   Записывает в p0 значение &r->points[r->npoints - 1]
781   Записывает в p1 значение &r->points[0]
782   Если (nsvg__ptEquals(p0->x, p0->y, p1->x, p1->y, r->distTol))
783     Операция — r->npoints--
784     Записывает в p0 значение &r->points[r->npoints - 1]
785     Записывает в closed значение 1
788   Если (shape->strokeDashCount > 0)
789     Объявляет — int idash = 0, dashState = 1;
790     Объявляет — float totalDist = 0, dashLen, allDashLen, dashOffset;
791     Объявляет — NSVGpoint cur;
793     Если (closed)
794       Вызывает nsvg__appendPathPoint(r, r->points[0])
797     Вызывает nsvg__duplicatePoints(r)
799     Записывает в r->npoints значение 0
800     Записывает в cur значение r->points2[0]
801     Вызывает nsvg__appendPathPoint(r, cur)
804     Записывает в allDashLen значение 0
805     Цикл — for (j = 0; j < shape->strokeDashCount; j++)
806       Обновляет allDashLen операцией += с shape->strokeDashArray[j]
807     Если (shape->strokeDashCount & 1)
808       Обновляет allDashLen операцией *= с 2.0f
810     Записывает в dashOffset значение fmodf(shape->strokeDashOffset, allDashLen)
811     Если (dashOffset < 0.0f)
812       Обновляет dashOffset операцией += с allDashLen
814     Цикл с условием — while (dashOffset > shape->strokeDashArray[idash])
815       Обновляет dashOffset операцией -= с shape->strokeDashArray[idash]
816       Записывает в idash значение (idash + 1) % shape->strokeDashCount
818     Записывает в dashLen значение (shape->strokeDashArray[idash] - dashOffset) * (scalex + scaley) * 0.5f
820     Цикл — for (j = 1; j < r->npoints2; )
821       Объявляет — float dx = r->points2[j].x - cur.x;
822       Объявляет — float dy = r->points2[j].y - cur.y;
823       Объявляет — float dist = sqrtf(dx * dx + dy * dy);
825       Если ((totalDist + dist) > dashLen)
827         Объявляет — float d = (dashLen - totalDist) / dist;
828         Объявляет — float x = cur.x + dx * d;
829         Объявляет — float y = cur.y + dy * d;
830         Вызывает nsvg__addPathPoint(r, x, y, NSVG_PT_CORNER)
833         Если (r->npoints > 1 && dashState)
834           Вызывает nsvg__prepareStroke(r, miterLimit, lineJoin)
835           Вызывает nsvg__expandStroke(r, r->points, r->npoints, 0, lineJoin, lineCap, lineWidth)
838         Записывает в dashState значение !dashState
839         Записывает в idash значение (idash + 1) % shape->strokeDashCount
840         Записывает в dashLen значение shape->strokeDashArray[idash] * (scalex + scaley) * 0.5f
842         Записывает в cur.x значение x
843         Записывает в cur.y значение y
844         Записывает в cur.flags значение NSVG_PT_CORNER
845         Записывает в totalDist значение 0.0f
846         Записывает в r->npoints значение 0
847         Вызывает nsvg__appendPathPoint(r, cur)
849       Иначе
850         Обновляет totalDist операцией += с dist
851         Записывает в cur значение r->points2[j]
852         Вызывает nsvg__appendPathPoint(r, cur)
853         Операция — j++
857     Если (r->npoints > 1 && dashState)
858       Вызывает nsvg__expandStroke(r, r->points, r->npoints, 0, lineJoin, lineCap, lineWidth)
860   Иначе
861     Вызывает nsvg__prepareStroke(r, miterLimit, lineJoin)
862     Вызывает nsvg__expandStroke(r, r->points, r->npoints, closed, lineJoin, lineCap, lineWidth)
```

<a id="sym-2089113"></a>

## nsvg__cmpEdge

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 867 · function

```
int nsvg__cmpEdge(const void * p,const void * q)
```

AST · строки 867–875

```
869 Объявляет — const NSVGedge* a = (const NSVGedge*)p;
870 Объявляет — const NSVGedge* b = (const NSVGedge*)q;
872 Если (a->y0 < b->y0)
872   Возвращает -1
873 Если (a->y0 > b->y0)
873   Возвращает 1
874 Возвращает 0
```

<a id="sym-2089114"></a>

## nsvg__addActive

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 878 · function

```
NSVGactiveEdge * nsvg__addActive(NSVGrasterizer * r,NSVGedge * e,float startPoint)
```

AST · строки 878–907

```
880 Объявляет — NSVGactiveEdge* z;
882 Если (r->freelist != NULL)
884   Записывает в z значение r->freelist
885   Записывает в r->freelist значение z->next
887 Иначе
889   Записывает в z значение (NSVGactiveEdge*)nsvg__alloc(r, sizeof(NSVGactiveEdge))
890   Если (z == NULL)
890     Возвращает NULL
893 Объявляет — float dxdy = (e->x1 - e->x0) / (e->y1 - e->y0);
896 Если (dxdy < 0)
897   Записывает в z->dx значение (int)(-floorf(NSVG__FIX * -dxdy))
898 Иначе
899   Записывает в z->dx значение (int)floorf(NSVG__FIX * dxdy)
900 Записывает в z->x значение (int)floorf(NSVG__FIX * (e->x0 + dxdy * (startPoint - e->y0)))
902 Записывает в z->ey значение e->y1
903 Записывает в z->next значение 0
904 Записывает в z->dir значение e->dir
906 Возвращает z
```

<a id="sym-2089115"></a>

## nsvg__freeActive

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 909 · function

```
void nsvg__freeActive(NSVGrasterizer * r,NSVGactiveEdge * z)
```

AST · строки 909–913

```
911 Записывает в z->next значение r->freelist
912 Записывает в r->freelist значение z
```

<a id="sym-2089116"></a>

## nsvg__fillScanline

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 915 · function

```
void nsvg__fillScanline(unsigned char * scanline,int len,int x0,int x1,int maxWeight,int * xmin,int * xmax)
```

AST · строки 915–941

```
917 Объявляет — int i = x0 >> NSVG__FIXSHIFT;
918 Объявляет — int j = x1 >> NSVG__FIXSHIFT;
919 Если (i < *xmin)
919   Записывает в *xmin значение i
920 Если (j > * xmax)
920   Записывает в *xmax значение j
921 Если (i < len && j >= 0)
922   Если (i == j)
924     Записывает в scanline[i] значение (unsigned char)(scanline[i] + ((x1 - x0) * maxWeight >> NSVG__FIXSHIFT))
926   Иначе
927     Если (i >= 0)
928       Записывает в scanline[i] значение (unsigned char)(scanline[i] + (((NSVG__FIX - (x0 & NSVG__FIXMASK)) * maxWeight) >> NSVG__FIXSHIFT))
929     Иначе
930       Записывает в i значение -1
932     Если (j < len)
933       Записывает в scanline[j] значение (unsigned char)(scanline[j] + (((x1 & NSVG__FIXMASK) * maxWeight) >> NSVG__FIXSHIFT))
934     Иначе
935       Записывает в j значение len
937     Цикл — for (++i; i < j; ++i) // fill pixels between x0 and x1
938       Записывает в scanline[i] значение (unsigned char)(scanline[i] + maxWeight)
```

<a id="sym-2089117"></a>

## nsvg__fillActiveEdges

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 946 · function

```
void nsvg__fillActiveEdges(unsigned char * scanline,int len,NSVGactiveEdge * e,int maxWeight,int * xmin,int * xmax,char fillRule)
```

AST · строки 946–981

```
949 Объявляет — int x0 = 0, w = 0;
951 Если (fillRule == NSVG_FILLRULE_NONZERO)
953   Цикл с условием — while (e != NULL)
954     Если (w == 0)
956       Записывает в x0 значение e->x
956       Обновляет w операцией += с e->dir
958     Иначе
959       Объявляет — int x1 = e->x;
959       Обновляет w операцией += с e->dir
961       Если (w == 0)
962         Вызывает nsvg__fillScanline(scanline, len, x0, x1, maxWeight, xmin, xmax)
964     Записывает в e значение e->next
967 Иначе
967   Если (fillRule == NSVG_FILLRULE_EVENODD)
969     Цикл с условием — while (e != NULL)
970       Если (w == 0)
972         Записывает в x0 значение e->x
972         Записывает в w значение 1
974       Иначе
975         Объявляет — int x1 = e->x;
975         Записывает в w значение 0
976         Вызывает nsvg__fillScanline(scanline, len, x0, x1, maxWeight, xmin, xmax)
978       Записывает в e значение e->next
```

<a id="sym-2089118"></a>

## nsvg__clampf

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 983 · function

```
float nsvg__clampf(float a,float mn,float mx)
```

AST · строки 983–983

```
983 Возвращает a < mn ? mn : (a > mx ? mx : a)
```

<a id="sym-2089119"></a>

## nsvg__RGBA

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 985 · function

```
unsigned int nsvg__RGBA(unsigned char r,unsigned char g,unsigned char b,unsigned char a)
```

AST · строки 985–988

```
987 Возвращает (r) | (g << 8) | (b << 16) | (a << 24)
```

<a id="sym-2089120"></a>

## nsvg__lerpRGBA

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 990 · function

```
unsigned int nsvg__lerpRGBA(unsigned int c0,unsigned int c1,float u)
```

AST · строки 990–998

```
992 Объявляет — int iu = (int)(nsvg__clampf(u, 0.0f, 1.0f) * 256.0f);
993 Объявляет — int r = (((c0) & 0xff) * (256 - iu) + (((c1) & 0xff) * iu)) >> 8;
994 Объявляет — int g = (((c0 >> 8) & 0xff) * (256 - iu) + (((c1 >> 8) & 0xff) * iu)) >> 8;
995 Объявляет — int b = (((c0 >> 16) & 0xff) * (256 - iu) + (((c1 >> 16) & 0xff) * iu)) >> 8;
996 Объявляет — int a = (((c0 >> 24) & 0xff) * (256 - iu) + (((c1 >> 24) & 0xff) * iu)) >> 8;
997 Возвращает nsvg__RGBA((unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a)
```

<a id="sym-2089121"></a>

## nsvg__applyOpacity

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 1000 · function

```
unsigned int nsvg__applyOpacity(unsigned int c,float u)
```

AST · строки 1000–1008

```
1002 Объявляет — int iu = (int)(nsvg__clampf(u, 0.0f, 1.0f) * 256.0f);
1003 Объявляет — int r = (c) & 0xff;
1004 Объявляет — int g = (c >> 8) & 0xff;
1005 Объявляет — int b = (c >> 16) & 0xff;
1006 Объявляет — int a = (((c >> 24) & 0xff) * iu) >> 8;
1007 Возвращает nsvg__RGBA((unsigned char)r, (unsigned char)g, (unsigned char)b, (unsigned char)a)
```

<a id="sym-2089122"></a>

## nsvg__div255

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 1010 · function

```
int nsvg__div255(int x)
```

AST · строки 1010–1013

```
1012 Возвращает ((x + 1) * 257) >> 16
```

<a id="sym-2089123"></a>

## nsvg__scanlineSolid

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 1015 · function

```
void nsvg__scanlineSolid(unsigned char * dst,int count,unsigned char * cover,int x,int y,float tx,float ty,float scalex,float scaley,NSVGcachedPaint * cache)
```

AST · строки 1015–1143

```
1019 Если (cache->type == NSVG_PAINT_COLOR)
1020   Объявляет — int i, cr, cg, cb, ca;
1021   Записывает в cr значение cache->colors[0] & 0xff
1022   Записывает в cg значение (cache->colors[0] >> 8) & 0xff
1023   Записывает в cb значение (cache->colors[0] >> 16) & 0xff
1024   Записывает в ca значение (cache->colors[0] >> 24) & 0xff
1026   Цикл — for (i = 0; i < count; i++)
1027     Объявляет — int r, g, b;
1028     Объявляет — int a = nsvg__div255((int)cover[0] * ca);
1029     Объявляет — int ia = 255 - a;
1031     Записывает в r значение nsvg__div255(cr * a)
1032     Записывает в g значение nsvg__div255(cg * a)
1033     Записывает в b значение nsvg__div255(cb * a)
1036     Обновляет r операцией += с nsvg__div255(ia * (int)dst[0])
1037     Обновляет g операцией += с nsvg__div255(ia * (int)dst[1])
1038     Обновляет b операцией += с nsvg__div255(ia * (int)dst[2])
1039     Обновляет a операцией += с nsvg__div255(ia * (int)dst[3])
1041     Записывает в dst[0] значение (unsigned char)r
1042     Записывает в dst[1] значение (unsigned char)g
1043     Записывает в dst[2] значение (unsigned char)b
1044     Записывает в dst[3] значение (unsigned char)a
1046     Операция — cover++
1047     Обновляет dst операцией += с 4
1050 Иначе
1050   Если (cache->type == NSVG_PAINT_LINEAR_GRADIENT)
1053     Объявляет — float fx, fy, dx, gy;
1054     Объявляет — float* t = cache->xform;
1055     Объявляет — int i, cr, cg, cb, ca;
1056     Объявляет — unsigned int c;
1058     Записывает в fx значение ((float)x - tx) / scalex
1059     Записывает в fy значение ((float)y - ty) / scaley
1060     Записывает в dx значение 1.0f / scalex
1062     Цикл — for (i = 0; i < count; i++)
1063       Объявляет — int r, g, b, a, ia;
1064       Записывает в gy значение fx * t[1] + fy * t[3] + t[5]
1065       Записывает в c значение cache->colors[(int)nsvg__clampf(gy * 255.0f, 0, 255.0f)]
1066       Записывает в cr значение (c) & 0xff
1067       Записывает в cg значение (c >> 8) & 0xff
1068       Записывает в cb значение (c >> 16) & 0xff
1069       Записывает в ca значение (c >> 24) & 0xff
1071       Записывает в a значение nsvg__div255((int)cover[0] * ca)
1072       Записывает в ia значение 255 - a
1075       Записывает в r значение nsvg__div255(cr * a)
1076       Записывает в g значение nsvg__div255(cg * a)
1077       Записывает в b значение nsvg__div255(cb * a)
1080       Обновляет r операцией += с nsvg__div255(ia * (int)dst[0])
1081       Обновляет g операцией += с nsvg__div255(ia * (int)dst[1])
1082       Обновляет b операцией += с nsvg__div255(ia * (int)dst[2])
1083       Обновляет a операцией += с nsvg__div255(ia * (int)dst[3])
1085       Записывает в dst[0] значение (unsigned char)r
1086       Записывает в dst[1] значение (unsigned char)g
1087       Записывает в dst[2] значение (unsigned char)b
1088       Записывает в dst[3] значение (unsigned char)a
1090       Операция — cover++
1091       Обновляет dst операцией += с 4
1092       Обновляет fx операцией += с dx
1095   Иначе
1095     Если (cache->type == NSVG_PAINT_RADIAL_GRADIENT)
1099       Объявляет — float fx, fy, dx, gx, gy, gd;
1100       Объявляет — float* t = cache->xform;
1101       Объявляет — int i, cr, cg, cb, ca;
1102       Объявляет — unsigned int c;
1104       Записывает в fx значение ((float)x - tx) / scalex
1105       Записывает в fy значение ((float)y - ty) / scaley
1106       Записывает в dx значение 1.0f / scalex
1108       Цикл — for (i = 0; i < count; i++)
1109         Объявляет — int r, g, b, a, ia;
1110         Записывает в gx значение fx * t[0] + fy * t[2] + t[4]
1111         Записывает в gy значение fx * t[1] + fy * t[3] + t[5]
1112         Записывает в gd значение sqrtf(gx * gx + gy * gy)
1113         Записывает в c значение cache->colors[(int)nsvg__clampf(gd * 255.0f, 0, 255.0f)]
1114         Записывает в cr значение (c) & 0xff
1115         Записывает в cg значение (c >> 8) & 0xff
1116         Записывает в cb значение (c >> 16) & 0xff
1117         Записывает в ca значение (c >> 24) & 0xff
1119         Записывает в a значение nsvg__div255((int)cover[0] * ca)
1120         Записывает в ia значение 255 - a
1123         Записывает в r значение nsvg__div255(cr * a)
1124         Записывает в g значение nsvg__div255(cg * a)
1125         Записывает в b значение nsvg__div255(cb * a)
1128         Обновляет r операцией += с nsvg__div255(ia * (int)dst[0])
1129         Обновляет g операцией += с nsvg__div255(ia * (int)dst[1])
1130         Обновляет b операцией += с nsvg__div255(ia * (int)dst[2])
1131         Обновляет a операцией += с nsvg__div255(ia * (int)dst[3])
1133         Записывает в dst[0] значение (unsigned char)r
1134         Записывает в dst[1] значение (unsigned char)g
1135         Записывает в dst[2] значение (unsigned char)b
1136         Записывает в dst[3] значение (unsigned char)a
1138         Операция — cover++
1139         Обновляет dst операцией += с 4
1140         Обновляет fx операцией += с dx
```

<a id="sym-2089124"></a>

## nsvg__rasterizeSortedEdges

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 1145 · function

```
void nsvg__rasterizeSortedEdges(NSVGrasterizer * r,float tx,float ty,float scalex,float scaley,NSVGcachedPaint * cache,char fillRule)
```

AST · строки 1145–1234

```
1147 Объявляет — NSVGactiveEdge* active = NULL;
1148 Объявляет — int y, s;
1149 Объявляет — int e = 0;
1150 Объявляет — int maxWeight = (255 / NSVG__SUBSAMPLES);
1151 Объявляет — int xmin, xmax;
1153 Цикл — for (y = 0; y < r->height; y++)
1154   Вызывает memset(r->scanline, 0, r->width)
1155   Записывает в xmin значение r->width
1156   Записывает в xmax значение 0
1157   Цикл — for (s = 0; s < NSVG__SUBSAMPLES; ++s)
1159     Объявляет — float scany = (float)(y * NSVG__SUBSAMPLES + s) + 0.5f;
1160     Объявляет — NSVGactiveEdge** step = &active;
1164     Цикл с условием — while (*step)
1165       Объявляет — NSVGactiveEdge* z = *step;
1166       Если (z->ey <= scany)
1167         Записывает в *step значение z->next
1169         Вызывает nsvg__freeActive(r, z)
1171       Иначе
1172         Обновляет z->x операцией += с z->dx
1173         Записывает в step значение &((*step)->next)
1178     Цикл — for (;;)
1179       Объявляет — int changed = 0;
1180       Записывает в step значение &active
1181       Цикл с условием — while (*step && (*step)->next)
1182         Если ((*step)->x > (*step)->next->x)
1183           Объявляет — NSVGactiveEdge* t = *step;
1184           Объявляет — NSVGactiveEdge* q = t->next;
1185           Записывает в t->next значение q->next
1186           Записывает в q->next значение t
1187           Записывает в *step значение q
1188           Записывает в changed значение 1
1190         Записывает в step значение &(*step)->next
1192       Если (!changed)
1192         Выходит из ближайшего цикла или switch — break;
1196     Цикл с условием — while (e < r->nedges && r->edges[e].y0 <= scany)
1197       Если (r->edges[e].y1 > scany)
1198         Объявляет — NSVGactiveEdge* z = nsvg__addActive(r, &r->edges[e], scany);
1199         Если (z == NULL)
1199           Выходит из ближайшего цикла или switch — break;
1201         Если (active == NULL)
1202           Записывает в active значение z
1204         Иначе
1204           Если (z->x < active->x)
1206             Записывает в z->next значение active
1207             Записывает в active значение z
1209           Иначе
1211             Объявляет — NSVGactiveEdge* p = active;
1212             Цикл с условием — while (p->next && p->next->x < z->x)
1213               Записывает в p значение p->next
1215             Записывает в z->next значение p->next
1216             Записывает в p->next значение z
1219       Операция — e++
1223     Если (active != NULL)
1224       Вызывает nsvg__fillActiveEdges(r->scanline, r->width, active, maxWeight, &xmin, &xmax, fillRule)
1227   Если (xmin < 0)
1227     Записывает в xmin значение 0
1228   Если (xmax > r->width - 1)
1228     Записывает в xmax значение r->width - 1
1229   Если (xmin <= xmax)
1230     Вызывает nsvg__scanlineSolid(&r->bitmap[y * r->stride] + xmin * 4, xmax - xmin + 1, &r->scanline[xmin], xmin, y, tx, ty, scalex, scaley, cache)
```

<a id="sym-2089125"></a>

## nsvg__unpremultiplyAlpha

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 1236 · function

```
void nsvg__unpremultiplyAlpha(unsigned char * image,int w,int h,int stride)
```

AST · строки 1236–1293

```
1238 Объявляет — int x, y;
1241 Цикл — for (y = 0; y < h; y++)
1242   Объявляет — unsigned char* row = &image[y * stride];
1243   Цикл — for (x = 0; x < w; x++)
1244     Объявляет — int r = row[0], g = row[1], b = row[2], a = row[3];
1245     Если (a != 0)
1246       Записывает в row[0] значение (unsigned char)(r * 255 / a)
1247       Записывает в row[1] значение (unsigned char)(g * 255 / a)
1248       Записывает в row[2] значение (unsigned char)(b * 255 / a)
1250     Обновляет row операцией += с 4
1255 Цикл — for (y = 0; y < h; y++)
1256   Объявляет — unsigned char* row = &image[y * stride];
1257   Цикл — for (x = 0; x < w; x++)
1258     Объявляет — int r = 0, g = 0, b = 0, a = row[3], n = 0;
1259     Если (a == 0)
1260       Если (x - 1 > 0 && row[-1] != 0)
1261         Обновляет r операцией += с row[-4]
1262         Обновляет g операцией += с row[-3]
1263         Обновляет b операцией += с row[-2]
1264         Операция — n++
1266       Если (x + 1 < w && row[7] != 0)
1267         Обновляет r операцией += с row[4]
1268         Обновляет g операцией += с row[5]
1269         Обновляет b операцией += с row[6]
1270         Операция — n++
1272       Если (y - 1 > 0 && row[-stride + 3] != 0)
1273         Обновляет r операцией += с row[-stride]
1274         Обновляет g операцией += с row[-stride + 1]
1275         Обновляет b операцией += с row[-stride + 2]
1276         Операция — n++
1278       Если (y + 1 < h && row[stride + 3] != 0)
1279         Обновляет r операцией += с row[stride]
1280         Обновляет g операцией += с row[stride + 1]
1281         Обновляет b операцией += с row[stride + 2]
1282         Операция — n++
1284       Если (n > 0)
1285         Записывает в row[0] значение (unsigned char)(r / n)
1286         Записывает в row[1] значение (unsigned char)(g / n)
1287         Записывает в row[2] значение (unsigned char)(b / n)
1290     Обновляет row операцией += с 4
```

<a id="sym-2089126"></a>

## nsvg__initPaint

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 1296 · function

```
void nsvg__initPaint(NSVGcachedPaint * cache,NSVGpaint * paint,float opacity)
```

AST · строки 1296–1355

```
1298 Объявляет — int i, j;
1299 Объявляет — NSVGgradient* grad;
1301 Записывает в cache->type значение paint->type
1303 Если (paint->type == NSVG_PAINT_COLOR)
1304   Записывает в cache->colors[0] значение nsvg__applyOpacity(paint->color, opacity)
1305   Завершает вызов без значения
1308 Записывает в grad значение paint->gradient
1310 Записывает в cache->spread значение grad->spread
1311 Вызывает memcpy(cache->xform, grad->xform, sizeof(float) * 6)
1313 Если (grad->nstops == 0)
1314   Цикл — for (i = 0; i < 256; i++)
1315     Записывает в cache->colors[i] значение 0
1316 Если (grad->nstops == 1)
1317   Цикл — for (i = 0; i < 256; i++)
1318     Записывает в cache->colors[i] значение nsvg__applyOpacity(grad->stops[i].color, opacity)
1320 Иначе
1321   Объявляет — unsigned int ca, cb = 0;
1322   Объявляет — float ua, ub, du, u;
1323   Объявляет — int ia, ib, count;
1325   Записывает в ca значение nsvg__applyOpacity(grad->stops[0].color, opacity)
1326   Записывает в ua значение nsvg__clampf(grad->stops[0].offset, 0, 1)
1327   Записывает в ub значение nsvg__clampf(grad->stops[grad->nstops - 1].offset, ua, 1)
1328   Записывает в ia значение (int)(ua * 255.0f)
1329   Записывает в ib значение (int)(ub * 255.0f)
1330   Цикл — for (i = 0; i < ia; i++)
1331     Записывает в cache->colors[i] значение ca
1334   Цикл — for (i = 0; i < grad->nstops - 1; i++)
1335     Записывает в ca значение nsvg__applyOpacity(grad->stops[i].color, opacity)
1336     Записывает в cb значение nsvg__applyOpacity(grad->stops[i + 1].color, opacity)
1337     Записывает в ua значение nsvg__clampf(grad->stops[i].offset, 0, 1)
1338     Записывает в ub значение nsvg__clampf(grad->stops[i + 1].offset, 0, 1)
1339     Записывает в ia значение (int)(ua * 255.0f)
1340     Записывает в ib значение (int)(ub * 255.0f)
1341     Записывает в count значение ib - ia
1342     Если (count <= 0)
1342       Переходит к следующей итерации — continue;
1343     Записывает в u значение 0
1344     Записывает в du значение 1.0f / (float)count
1345     Цикл — for (j = 0; j < count; j++)
1346       Записывает в cache->colors[ia + j] значение nsvg__lerpRGBA(ca, cb, u)
1347       Обновляет u операцией += с du
1351   Цикл — for (i = ib; i < 256; i++)
1352     Записывает в cache->colors[i] значение cb
```

<a id="sym-2089127"></a>

## nsvgRasterizeFull

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 1394 · function

```
void nsvgRasterizeFull(NSVGrasterizer * r,NSVGimage * image,float tx,float ty,float scalex,float scaley,unsigned char * dst,int w,int h,int stride)
```

AST · строки 1394–1479

```
1398 Объявляет — NSVGshape* shape = NULL;
1399 Объявляет — NSVGedge* e = NULL;
1400 Объявляет — NSVGcachedPaint cache;
1401 Объявляет — int i;
1403 Записывает в r->bitmap значение dst
1404 Записывает в r->width значение w
1405 Записывает в r->height значение h
1406 Записывает в r->stride значение stride
1408 Если (w > r->cscanline)
1409   Записывает в r->cscanline значение w
1410   Записывает в r->scanline значение (unsigned char*)realloc(r->scanline, w)
1411   Если (r->scanline == NULL)
1411     Завершает вызов без значения
1414 Цикл — for (i = 0; i < h; i++)
1415   Вызывает memset(&dst[i * stride], 0, w * 4)
1417 Цикл — for (shape = image->shapes; shape != NULL; shape = shape->next)
1418   Если (!(shape->flags & NSVG_FLAGS_VISIBLE))
1419     Переходит к следующей итерации — continue;
1421   Если (shape->fill.type != NSVG_PAINT_NONE)
1422     Вызывает nsvg__resetPool(r)
1423     Записывает в r->freelist значение NULL
1424     Записывает в r->nedges значение 0
1426     Вызывает nsvg__flattenShape(r, shape, scalex, scaley)
1429     Цикл — for (i = 0; i < r->nedges; i++)
1430       Записывает в e значение &r->edges[i]
1431       Записывает в e->x0 значение tx + e->x0
1432       Записывает в e->y0 значение (ty + e->y0) * NSVG__SUBSAMPLES
1433       Записывает в e->x1 значение tx + e->x1
1434       Записывает в e->y1 значение (ty + e->y1) * NSVG__SUBSAMPLES
1438     Вызывает qsort(r->edges, r->nedges, sizeof(NSVGedge), nsvg__cmpEdge)
1441     Вызывает nsvg__initPaint(&cache, &shape->fill, shape->opacity)
1443     Вызывает nsvg__rasterizeSortedEdges(r, tx, ty, scalex, scaley, &cache, shape->fillRule)
1445   Если (shape->stroke.type != NSVG_PAINT_NONE && (shape->strokeWidth * (scalex + scaley) * 0.5f) > 0.01f)
1446     Вызывает nsvg__resetPool(r)
1447     Записывает в r->freelist значение NULL
1448     Записывает в r->nedges значение 0
1450     Вызывает nsvg__flattenShapeStroke(r, shape, scalex, scaley)
1455     Цикл — for (i = 0; i < r->nedges; i++)
1456       Записывает в e значение &r->edges[i]
1457       Записывает в e->x0 значение tx + e->x0
1458       Записывает в e->y0 значение (ty + e->y0) * NSVG__SUBSAMPLES
1459       Записывает в e->x1 значение tx + e->x1
1460       Записывает в e->y1 значение (ty + e->y1) * NSVG__SUBSAMPLES
1464     Вызывает qsort(r->edges, r->nedges, sizeof(NSVGedge), nsvg__cmpEdge)
1467     Вызывает nsvg__initPaint(&cache, &shape->stroke, shape->opacity)
1469     Вызывает nsvg__rasterizeSortedEdges(r, tx, ty, scalex, scaley, &cache, NSVG_FILLRULE_NONZERO)
1473 Вызывает nsvg__unpremultiplyAlpha(dst, w, h, stride)
1475 Записывает в r->bitmap значение NULL
1476 Записывает в r->width значение 0
1477 Записывает в r->height значение 0
1478 Записывает в r->stride значение 0
```

<a id="sym-2089128"></a>

## nsvgRasterize

Source/ThirdParty/nanosvg/src/nanosvgrast.h, строка 1481 · function

```
void nsvgRasterize(NSVGrasterizer * r,NSVGimage * image,float tx,float ty,float scale,unsigned char * dst,int w,int h,int stride)
```

Возвращает результат nsvgRasterizeFull с аргументами r, image, tx, ty, scale, scale, dst, w, h, stride. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1481–1486

```
1485 Возвращает nsvgRasterizeFull(r, image, tx, ty, scale, scale, dst, w, h, stride)
```

<a id="sym-2089129"></a>

## nghttp2_rcbuf_incref

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 512 · prototype

```
NGHTTP2_EXTERN void nghttp2_rcbuf_incref(nghttp2_rcbuf * rcbuf)
```

Комментарий исходника

```
@function

Increments the reference count of |rcbuf| by 1.
```

<a id="sym-2089130"></a>

## nghttp2_rcbuf_decref

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 521 · prototype

```
NGHTTP2_EXTERN void nghttp2_rcbuf_decref(nghttp2_rcbuf * rcbuf)
```

Комментарий исходника

```
@function

Decrements the reference count of |rcbuf| by 1.  If the reference
count becomes zero, the object pointed by |rcbuf| will be freed.
In this case, application must not use |rcbuf| again.
```

<a id="sym-2089131"></a>

## nghttp2_rcbuf_get_buf

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 528 · prototype

```
NGHTTP2_EXTERN nghttp2_vec nghttp2_rcbuf_get_buf(nghttp2_rcbuf * rcbuf)
```

Комментарий исходника

```
@function

Returns the underlying buffer managed by |rcbuf|.
```

<a id="sym-2089132"></a>

## nghttp2_rcbuf_is_static

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 537 · prototype

```
NGHTTP2_EXTERN int nghttp2_rcbuf_is_static(const nghttp2_rcbuf * rcbuf)
```

Комментарий исходника

```
@function

Returns nonzero if the underlying buffer is statically allocated,
and 0 otherwise. This can be useful for language bindings that wish
to avoid creating duplicate strings for these buffers.
```

<a id="sym-2089133"></a>

## nghttp2_session_callbacks_new

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2476 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_callbacks_new(nghttp2_session_callbacks ** callbacks_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089134"></a>

## nghttp2_session_callbacks_del

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2485 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_del(nghttp2_session_callbacks * callbacks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089135"></a>

## nghttp2_session_callbacks_set_send_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2501 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_send_callback(nghttp2_session_callbacks * cbs,nghttp2_send_callback send_callback)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_session_callbacks_set_send_callback2()`
  with :type:`nghttp2_send_callback2` instead.

Sets callback function invoked when a session wants to send data to
the remote peer.  This callback is not necessary if the application
uses solely `nghttp2_session_mem_send()` to serialize data to
transmit.
```

<a id="sym-2089136"></a>

## nghttp2_session_callbacks_set_send_callback2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2514 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_send_callback2(nghttp2_session_callbacks * cbs,nghttp2_send_callback2 send_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when a session wants to send data to
the remote peer.  This callback is not necessary if the application
uses solely `nghttp2_session_mem_send2()` to serialize data to
transmit.
```

<a id="sym-2089137"></a>

## nghttp2_session_callbacks_set_recv_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2531 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_recv_callback(nghttp2_session_callbacks * cbs,nghttp2_recv_callback recv_callback)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_session_callbacks_set_recv_callback2()`
  with :type:`nghttp2_recv_callback2` instead.

Sets callback function invoked when the a session wants to receive
data from the remote peer.  This callback is not necessary if the
application uses solely `nghttp2_session_mem_recv()` to process
received data.
```

<a id="sym-2089138"></a>

## nghttp2_session_callbacks_set_recv_callback2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2544 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_recv_callback2(nghttp2_session_callbacks * cbs,nghttp2_recv_callback2 recv_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when the a session wants to receive
data from the remote peer.  This callback is not necessary if the
application uses solely `nghttp2_session_mem_recv2()` to process
received data.
```

<a id="sym-2089139"></a>

## nghttp2_session_callbacks_set_on_frame_recv_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2553 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_frame_recv_callback(nghttp2_session_callbacks * cbs,nghttp2_on_frame_recv_callback on_frame_recv_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked by `nghttp2_session_recv()` and
`nghttp2_session_mem_recv2()` when a frame is received.
```

<a id="sym-2089140"></a>

## nghttp2_session_callbacks_set_on_invalid_frame_recv_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2565 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_invalid_frame_recv_callback(nghttp2_session_callbacks * cbs,nghttp2_on_invalid_frame_recv_callback on_invalid_frame_recv_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089141"></a>

## nghttp2_session_callbacks_set_on_data_chunk_recv_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2575 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_data_chunk_recv_callback(nghttp2_session_callbacks * cbs,nghttp2_on_data_chunk_recv_callback on_data_chunk_recv_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when a chunk of data in DATA frame
is received.
```

<a id="sym-2089142"></a>

## nghttp2_session_callbacks_set_before_frame_send_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2584 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_before_frame_send_callback(nghttp2_session_callbacks * cbs,nghttp2_before_frame_send_callback before_frame_send_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked before a non-DATA frame is sent.
```

<a id="sym-2089143"></a>

## nghttp2_session_callbacks_set_on_frame_send_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2593 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_frame_send_callback(nghttp2_session_callbacks * cbs,nghttp2_on_frame_send_callback on_frame_send_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked after a frame is sent.
```

<a id="sym-2089144"></a>

## nghttp2_session_callbacks_set_on_frame_not_send_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2603 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_frame_not_send_callback(nghttp2_session_callbacks * cbs,nghttp2_on_frame_not_send_callback on_frame_not_send_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when a non-DATA frame is not sent
because of an error.
```

<a id="sym-2089145"></a>

## nghttp2_session_callbacks_set_on_stream_close_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2612 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_stream_close_callback(nghttp2_session_callbacks * cbs,nghttp2_on_stream_close_callback on_stream_close_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when the stream is closed.
```

<a id="sym-2089146"></a>

## nghttp2_session_callbacks_set_on_begin_headers_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2622 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_begin_headers_callback(nghttp2_session_callbacks * cbs,nghttp2_on_begin_headers_callback on_begin_headers_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when the reception of header block
in HEADERS or PUSH_PROMISE is started.
```

<a id="sym-2089147"></a>

## nghttp2_session_callbacks_set_on_header_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2635 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_header_callback(nghttp2_session_callbacks * cbs,nghttp2_on_header_callback on_header_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when a header name/value pair is
received.  If both
`nghttp2_session_callbacks_set_on_header_callback()` and
`nghttp2_session_callbacks_set_on_header_callback2()` are used to
set callbacks, the latter has the precedence.
```

<a id="sym-2089148"></a>

## nghttp2_session_callbacks_set_on_header_callback2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2645 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_header_callback2(nghttp2_session_callbacks * cbs,nghttp2_on_header_callback2 on_header_callback2)
```

Комментарий исходника

```
@function

Sets callback function invoked when a header name/value pair is
received.
```

<a id="sym-2089149"></a>

## nghttp2_session_callbacks_set_on_invalid_header_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2658 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_invalid_header_callback(nghttp2_session_callbacks * cbs,nghttp2_on_invalid_header_callback on_invalid_header_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when a invalid header name/value
pair is received.  If both
`nghttp2_session_callbacks_set_on_invalid_header_callback()` and
`nghttp2_session_callbacks_set_on_invalid_header_callback2()` are
used to set callbacks, the latter takes the precedence.
```

<a id="sym-2089150"></a>

## nghttp2_session_callbacks_set_on_invalid_header_callback2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2668 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_invalid_header_callback2(nghttp2_session_callbacks * cbs,nghttp2_on_invalid_header_callback2 on_invalid_header_callback2)
```

Комментарий исходника

```
@function

Sets callback function invoked when a invalid header name/value
pair is received.
```

<a id="sym-2089151"></a>

## nghttp2_session_callbacks_set_select_padding_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2686 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_select_padding_callback(nghttp2_session_callbacks * cbs,nghttp2_select_padding_callback select_padding_callback)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use
  `nghttp2_session_callbacks_set_select_padding_callback2()` with
  :type:`nghttp2_select_padding_callback2` instead.

Sets callback function invoked when the library asks application
how many padding bytes are required for the transmission of the
given frame.
```

<a id="sym-2089152"></a>

## nghttp2_session_callbacks_set_select_padding_callback2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2699 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_select_padding_callback2(nghttp2_session_callbacks * cbs,nghttp2_select_padding_callback2 select_padding_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when the library asks application
how many padding bytes are required for the transmission of the
given frame.
```

<a id="sym-2089153"></a>

## nghttp2_session_callbacks_set_data_source_read_length_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2717 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_data_source_read_length_callback(nghttp2_session_callbacks * cbs,nghttp2_data_source_read_length_callback data_source_read_length_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089154"></a>

## nghttp2_session_callbacks_set_data_source_read_length_callback2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2730 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_data_source_read_length_callback2(nghttp2_session_callbacks * cbs,nghttp2_data_source_read_length_callback2 data_source_read_length_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089155"></a>

## nghttp2_session_callbacks_set_on_begin_frame_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2739 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_begin_frame_callback(nghttp2_session_callbacks * cbs,nghttp2_on_begin_frame_callback on_begin_frame_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when a frame header is received.
```

<a id="sym-2089156"></a>

## nghttp2_session_callbacks_set_send_data_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2750 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_send_data_callback(nghttp2_session_callbacks * cbs,nghttp2_send_data_callback send_data_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when
:enum:`nghttp2_data_flag.NGHTTP2_DATA_FLAG_NO_COPY` is used in
:type:`nghttp2_data_source_read_callback2` to avoid data copy.
```

<a id="sym-2089157"></a>

## nghttp2_session_callbacks_set_pack_extension_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2767 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_pack_extension_callback(nghttp2_session_callbacks * cbs,nghttp2_pack_extension_callback pack_extension_callback)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use
  `nghttp2_session_callbacks_set_pack_extension_callback2()` with
  :type:`nghttp2_pack_extension_callback2` instead.

Sets callback function invoked when the library asks the
application to pack extension frame payload in wire format.
```

<a id="sym-2089158"></a>

## nghttp2_session_callbacks_set_pack_extension_callback2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2779 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_pack_extension_callback2(nghttp2_session_callbacks * cbs,nghttp2_pack_extension_callback2 pack_extension_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when the library asks the
application to pack extension frame payload in wire format.
```

<a id="sym-2089159"></a>

## nghttp2_session_callbacks_set_unpack_extension_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2789 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_unpack_extension_callback(nghttp2_session_callbacks * cbs,nghttp2_unpack_extension_callback unpack_extension_callback)
```

Комментарий исходника

```
@function

Sets callback function invoked when the library asks the
application to unpack extension frame payload from wire format.
```

<a id="sym-2089160"></a>

## nghttp2_session_callbacks_set_on_extension_chunk_recv_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2800 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_on_extension_chunk_recv_callback(nghttp2_session_callbacks * cbs,nghttp2_on_extension_chunk_recv_callback on_extension_chunk_recv_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089161"></a>

## nghttp2_session_callbacks_set_error_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2820 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_error_callback(nghttp2_session_callbacks * cbs,nghttp2_error_callback error_callback)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use
  `nghttp2_session_callbacks_set_error_callback2()` with
  :type:`nghttp2_error_callback2` instead.

Sets callback function invoked when library tells error message to
the application.

If both :type:`nghttp2_error_callback` and
:type:`nghttp2_error_callback2` are set, the latter takes
precedence.
```

<a id="sym-2089162"></a>

## nghttp2_session_callbacks_set_error_callback2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2833 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_callbacks_set_error_callback2(nghttp2_session_callbacks * cbs,nghttp2_error_callback2 error_callback2)
```

Комментарий исходника

```
@function

Sets callback function invoked when library tells error code, and
message to the application.

If both :type:`nghttp2_error_callback` and
:type:`nghttp2_error_callback2` are set, the latter takes
precedence.
```

<a id="sym-2089163"></a>

## nghttp2_option_new

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2955 · prototype

```
NGHTTP2_EXTERN int nghttp2_option_new(nghttp2_option ** option_ptr)
```

Комментарий исходника

```
@function

Initializes |*option_ptr| with default values.

When the application finished using this object, it can use
`nghttp2_option_del()` to free its memory.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089164"></a>

## nghttp2_option_del

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2963 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_del(nghttp2_option * option)
```

Комментарий исходника

```
@function

Frees any resources allocated for |option|.  If |option| is
``NULL``, this function does nothing.
```

<a id="sym-2089165"></a>

## nghttp2_option_set_no_auto_window_update

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2976 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_no_auto_window_update(nghttp2_option * option,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089166"></a>

## nghttp2_option_set_peer_max_concurrent_streams

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 2994 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_peer_max_concurrent_streams(nghttp2_option * option,uint32_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089167"></a>

## nghttp2_option_set_no_recv_client_magic

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3017 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_no_recv_client_magic(nghttp2_option * option,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089168"></a>

## nghttp2_option_set_no_http_messaging

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3032 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_no_http_messaging(nghttp2_option * option,int val)
```

Комментарий исходника

```
@function

By default, nghttp2 library enforces subset of HTTP Messaging rules
described in `HTTP/2 specification, section 8
<https://tools.ietf.org/html/rfc7540#section-8>`_.  See
:ref:`http-messaging` section for details.  For those applications
who use nghttp2 library as non-HTTP use, give nonzero to |val| to
disable this enforcement.  Please note that disabling this feature
does not change the fundamental client and server model of HTTP.
That is, even if the validation is disabled, only client can send
requests.
```

<a id="sym-2089169"></a>

## nghttp2_option_set_max_reserved_remote_streams

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3051 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_max_reserved_remote_streams(nghttp2_option * option,uint32_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089170"></a>

## nghttp2_option_set_user_recv_extension_type

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3068 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_user_recv_extension_type(nghttp2_option * option,uint8_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089171"></a>

## nghttp2_option_set_builtin_recv_extension_type

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3088 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_builtin_recv_extension_type(nghttp2_option * option,uint8_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089172"></a>

## nghttp2_option_set_no_auto_ping_ack

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3102 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_no_auto_ping_ack(nghttp2_option * option,int val)
```

Комментарий исходника

```
@function

This option prevents the library from sending PING frame with ACK
flag set automatically when PING frame without ACK flag set is
received.  If this option is set to nonzero, the library won't send
PING frame with ACK flag set in the response for incoming PING
frame.  The application can send PING frame with ACK flag set using
`nghttp2_submit_ping()` with :enum:`nghttp2_flag.NGHTTP2_FLAG_ACK`
as flags parameter.
```

<a id="sym-2089173"></a>

## nghttp2_option_set_max_send_header_block_length

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3117 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_max_send_header_block_length(nghttp2_option * option,size_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089174"></a>

## nghttp2_option_set_max_deflate_dynamic_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3130 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_max_deflate_dynamic_table_size(nghttp2_option * option,size_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089175"></a>

## nghttp2_option_set_no_closed_streams

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3145 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_no_closed_streams(nghttp2_option * option,int val)
```

Комментарий исходника

```
@function

This option prevents the library from retaining closed streams to
maintain the priority tree.  If this option is set to nonzero,
applications can discard closed stream completely to save memory.

If
:enum:`nghttp2_settings_id.NGHTTP2_SETTINGS_NO_RFC7540_PRIORITIES`
of value of 1 is submitted via `nghttp2_submit_settings()`, any
closed streams are not retained regardless of this option.
```

<a id="sym-2089176"></a>

## nghttp2_option_set_max_outbound_ack

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3156 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_max_outbound_ack(nghttp2_option * option,size_t val)
```

Комментарий исходника

```
@function

This function sets the maximum number of outgoing SETTINGS ACK and
PING ACK frames retained in :type:`nghttp2_session` object.  If
more than those frames are retained, the peer is considered to be
misbehaving and session will be closed.  The default value is 1000.
```

<a id="sym-2089177"></a>

## nghttp2_option_set_max_settings

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3167 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_max_settings(nghttp2_option * option,size_t val)
```

Комментарий исходника

```
@function

This function sets the maximum number of SETTINGS entries per
SETTINGS frame that will be accepted. If more than those entries
are received, the peer is considered to be misbehaving and session
will be closed. The default value is 32.
```

<a id="sym-2089178"></a>

## nghttp2_option_set_server_fallback_rfc7540_priorities

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3185 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_server_fallback_rfc7540_priorities(nghttp2_option * option,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089179"></a>

## nghttp2_option_set_no_rfc9113_leading_and_trailing_ws_validation

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3197 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_no_rfc9113_leading_and_trailing_ws_validation(nghttp2_option * option,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089180"></a>

## nghttp2_option_set_stream_reset_rate_limit

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3214 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_stream_reset_rate_limit(nghttp2_option * option,uint64_t burst,uint64_t rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089181"></a>

## nghttp2_option_set_max_continuations

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3225 · prototype

```
NGHTTP2_EXTERN void nghttp2_option_set_max_continuations(nghttp2_option * option,size_t val)
```

Комментарий исходника

```
@function

This function sets the maximum number of CONTINUATION frames
following an incoming HEADER frame.  If more than those frames are
received, the remote endpoint is considered to be misbehaving and
session will be closed.  The default value is 8.
```

<a id="sym-2089182"></a>

## nghttp2_session_client_new

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3250 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_client_new(nghttp2_session ** session_ptr,const nghttp2_session_callbacks * callbacks,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089183"></a>

## nghttp2_session_server_new

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3276 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_server_new(nghttp2_session ** session_ptr,const nghttp2_session_callbacks * callbacks,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089184"></a>

## nghttp2_session_client_new2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3302 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_client_new2(nghttp2_session ** session_ptr,const nghttp2_session_callbacks * callbacks,void * user_data,const nghttp2_option * option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089185"></a>

## nghttp2_session_server_new2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3328 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_server_new2(nghttp2_session ** session_ptr,const nghttp2_session_callbacks * callbacks,void * user_data,const nghttp2_option * option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089186"></a>

## nghttp2_session_client_new3

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3353 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_client_new3(nghttp2_session ** session_ptr,const nghttp2_session_callbacks * callbacks,void * user_data,const nghttp2_option * option,nghttp2_mem * mem)
```

Комментарий исходника

```
@function

Like `nghttp2_session_client_new2()`, but with additional custom
memory allocator specified in the |mem|.

The |mem| can be ``NULL`` and the call is equivalent to
`nghttp2_session_client_new2()`.

This function does not take ownership |mem|.  The application is
responsible for freeing |mem|.

The library code does not refer to |mem| pointer after this
function returns, so the application can safely free it.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089187"></a>

## nghttp2_session_server_new3

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3378 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_server_new3(nghttp2_session ** session_ptr,const nghttp2_session_callbacks * callbacks,void * user_data,const nghttp2_option * option,nghttp2_mem * mem)
```

Комментарий исходника

```
@function

Like `nghttp2_session_server_new2()`, but with additional custom
memory allocator specified in the |mem|.

The |mem| can be ``NULL`` and the call is equivalent to
`nghttp2_session_server_new2()`.

This function does not take ownership |mem|.  The application is
responsible for freeing |mem|.

The library code does not refer to |mem| pointer after this
function returns, so the application can safely free it.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089188"></a>

## nghttp2_session_del

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3388 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_del(nghttp2_session * session)
```

Комментарий исходника

```
@function

Frees any resources allocated for |session|.  If |session| is
``NULL``, this function does nothing.
```

<a id="sym-2089189"></a>

## nghttp2_session_send

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3445 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_send(nghttp2_session * session)
```

Комментарий исходника

```
@function

Sends pending frames to the remote peer.

This function retrieves the highest prioritized frame from the
outbound queue and sends it to the remote peer.  It does this as
many times as possible until the user callback
:type:`nghttp2_send_callback2` returns
:enum:`nghttp2_error.NGHTTP2_ERR_WOULDBLOCK`, the outbound queue
becomes empty or flow control is triggered (remote window size
becomes depleted or maximum number of concurrent streams is
reached).  This function calls several callback functions which are
passed when initializing the |session|.  Here is the simple time
chart which tells when each callback is invoked:

1. Get the next frame to send from outbound queue.

2. Prepare transmission of the frame.

3. If the control frame cannot be sent because some preconditions
   are not met (e.g., request HEADERS cannot be sent after GOAWAY),
   :type:`nghttp2_on_frame_not_send_callback` is invoked.  Abort
   the following steps.

4. If the frame is HEADERS, PUSH_PROMISE or DATA,
   :type:`nghttp2_select_padding_callback` is invoked.

5. If the frame is request HEADERS, the stream is opened here.

6. :type:`nghttp2_before_frame_send_callback` is invoked.

7. If :enum:`nghttp2_error.NGHTTP2_ERR_CANCEL` is returned from
   :type:`nghttp2_before_frame_send_callback`, the current frame
   transmission is canceled, and
   :type:`nghttp2_on_frame_not_send_callback` is invoked.  Abort
   the following steps.

8. :type:`nghttp2_send_callback2` is invoked one or more times to
   send the frame.

9. :type:`nghttp2_on_frame_send_callback` is invoked.

10. If the transmission of the frame triggers closure of the
    stream, the stream is closed and
    :type:`nghttp2_on_stream_close_callback` is invoked.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_CALLBACK_FAILURE`
    The callback function failed.
```

<a id="sym-2089190"></a>

## nghttp2_session_mem_send

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3491 · prototype

```
NGHTTP2_EXTERN ssize_t nghttp2_session_mem_send(nghttp2_session * session,const uint8_t ** data_ptr)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_session_mem_send2()` instead.

Returns the serialized data to send.

This function behaves like `nghttp2_session_send()` except that it
does not use :type:`nghttp2_send_callback` to transmit data.
Instead, it assigns the pointer to the serialized data to the
|*data_ptr| and returns its length.  The other callbacks are called
in the same way as they are in `nghttp2_session_send()`.

If no data is available to send, this function returns 0.

This function may not return all serialized data in one invocation.
To get all data, call this function repeatedly until it returns 0
or one of negative error codes.

The assigned |*data_ptr| is valid until the next call of
`nghttp2_session_mem_send()` or `nghttp2_session_send()`.

The caller must send all data before sending the next chunk of
data.

This function returns the length of the data pointed by the
|*data_ptr| if it succeeds, or one of the following negative error
codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.

.. note::

  This function may produce very small byte string.  If that is the
  case, and application disables Nagle algorithm (``TCP_NODELAY``),
  then writing this small chunk leads to very small packet, and it
  is very inefficient.  An application should be responsible to
  buffer up small chunks of data as necessary to avoid this
  situation.
```

<a id="sym-2089191"></a>

## nghttp2_session_mem_send2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3536 · prototype

```
NGHTTP2_EXTERN nghttp2_ssize nghttp2_session_mem_send2(nghttp2_session * session,const uint8_t ** data_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089192"></a>

## nghttp2_session_recv

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3606 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_recv(nghttp2_session * session)
```

Комментарий исходника

```
@function

Receives frames from the remote peer.

This function receives as many frames as possible until the user
callback :type:`nghttp2_recv_callback` returns
:enum:`nghttp2_error.NGHTTP2_ERR_WOULDBLOCK`.  This function calls
several callback functions which are passed when initializing the
|session|.  Here is the simple time chart which tells when each
callback is invoked:

1. :type:`nghttp2_recv_callback` is invoked one or more times to
   receive frame header.

2. When frame header is received,
   :type:`nghttp2_on_begin_frame_callback` is invoked.

3. If the frame is DATA frame:

   1. :type:`nghttp2_recv_callback` is invoked to receive DATA
      payload. For each chunk of data,
      :type:`nghttp2_on_data_chunk_recv_callback` is invoked.

   2. If one DATA frame is completely received,
      :type:`nghttp2_on_frame_recv_callback` is invoked.  If the
      reception of the frame triggers the closure of the stream,
      :type:`nghttp2_on_stream_close_callback` is invoked.

4. If the frame is the control frame:

   1. :type:`nghttp2_recv_callback` is invoked one or more times to
      receive whole frame.

   2. If the received frame is valid, then following actions are
      taken.  If the frame is either HEADERS or PUSH_PROMISE,
      :type:`nghttp2_on_begin_headers_callback` is invoked.  Then
      :type:`nghttp2_on_header_callback` is invoked for each header
      name/value pair.  For invalid header field,
      :type:`nghttp2_on_invalid_header_callback` is called.  After
      all name/value pairs are emitted successfully,
      :type:`nghttp2_on_frame_recv_callback` is invoked.  For other
      frames, :type:`nghttp2_on_frame_recv_callback` is invoked.
      If the reception of the frame triggers the closure of the
      stream, :type:`nghttp2_on_stream_close_callback` is invoked.

   3. If the received frame is unpacked but is interpreted as
      invalid, :type:`nghttp2_on_invalid_frame_recv_callback` is
      invoked.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_EOF`
    The remote peer did shutdown on the connection.
:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_CALLBACK_FAILURE`
    The callback function failed.
:enum:`nghttp2_error.NGHTTP2_ERR_BAD_CLIENT_MAGIC`
    Invalid client magic was detected.  This error only returns
    when |session| was configured as server and
    `nghttp2_option_set_no_recv_client_magic()` is not used with
    nonzero value.
:enum:`nghttp2_error.NGHTTP2_ERR_FLOODED`
    Flooding was detected in this HTTP/2 session, and it must be
    closed.  This is most likely caused by misbehaviour of peer.
```

<a id="sym-2089193"></a>

## nghttp2_session_mem_recv

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3650 · prototype

```
NGHTTP2_EXTERN ssize_t nghttp2_session_mem_recv(nghttp2_session * session,const uint8_t * in,size_t inlen)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_session_mem_recv2()` instead.

Processes data |in| as an input from the remote endpoint.  The
|inlen| indicates the number of bytes to receive in the |in|.

This function behaves like `nghttp2_session_recv()` except that it
does not use :type:`nghttp2_recv_callback` to receive data; the
|in| is the only data for the invocation of this function.  If all
bytes are processed, this function returns.  The other callbacks
are called in the same way as they are in `nghttp2_session_recv()`.

In the current implementation, this function always tries to
processes |inlen| bytes of input data unless either an error occurs or
:enum:`nghttp2_error.NGHTTP2_ERR_PAUSE` is returned from
:type:`nghttp2_on_header_callback` or
:type:`nghttp2_on_data_chunk_recv_callback`.  If
:enum:`nghttp2_error.NGHTTP2_ERR_PAUSE` is used, the return value
includes the number of bytes which was used to produce the data or
frame for the callback.

This function returns the number of processed bytes, or one of the
following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_CALLBACK_FAILURE`
    The callback function failed.
:enum:`nghttp2_error.NGHTTP2_ERR_BAD_CLIENT_MAGIC`
    Invalid client magic was detected.  This error only returns
    when |session| was configured as server and
    `nghttp2_option_set_no_recv_client_magic()` is not used with
    nonzero value.
:enum:`nghttp2_error.NGHTTP2_ERR_FLOODED`
    Flooding was detected in this HTTP/2 session, and it must be
    closed.  This is most likely caused by misbehaviour of peer.
```

<a id="sym-2089194"></a>

## nghttp2_session_mem_recv2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3693 · prototype

```
NGHTTP2_EXTERN nghttp2_ssize nghttp2_session_mem_recv2(nghttp2_session * session,const uint8_t * in,size_t inlen)
```

Комментарий исходника

```
@function

Processes data |in| as an input from the remote endpoint.  The
|inlen| indicates the number of bytes to receive in the |in|.

This function behaves like `nghttp2_session_recv()` except that it
does not use :type:`nghttp2_recv_callback` to receive data; the
|in| is the only data for the invocation of this function.  If all
bytes are processed, this function returns.  The other callbacks
are called in the same way as they are in `nghttp2_session_recv()`.

In the current implementation, this function always tries to
processes |inlen| bytes of input data unless either an error occurs or
:enum:`nghttp2_error.NGHTTP2_ERR_PAUSE` is returned from
:type:`nghttp2_on_header_callback` or
:type:`nghttp2_on_data_chunk_recv_callback`.  If
:enum:`nghttp2_error.NGHTTP2_ERR_PAUSE` is used, the return value
includes the number of bytes which was used to produce the data or
frame for the callback.

This function returns the number of processed bytes, or one of the
following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_CALLBACK_FAILURE`
    The callback function failed.
:enum:`nghttp2_error.NGHTTP2_ERR_BAD_CLIENT_MAGIC`
    Invalid client magic was detected.  This error only returns
    when |session| was configured as server and
    `nghttp2_option_set_no_recv_client_magic()` is not used with
    nonzero value.
:enum:`nghttp2_error.NGHTTP2_ERR_FLOODED`
    Flooding was detected in this HTTP/2 session, and it must be
    closed.  This is most likely caused by misbehaviour of peer.
```

<a id="sym-2089195"></a>

## nghttp2_session_resume_data

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3711 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_resume_data(nghttp2_session * session,int32_t stream_id)
```

Комментарий исходника

```
@function

Puts back previously deferred DATA frame in the stream |stream_id|
to the outbound queue.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The stream does not exist; or no deferred data exist.
:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089196"></a>

## nghttp2_session_want_read

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3724 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_want_read(nghttp2_session * session)
```

Комментарий исходника

```
@function

Returns nonzero value if |session| wants to receive data from the
remote peer.

If both `nghttp2_session_want_read()` and
`nghttp2_session_want_write()` return 0, the application should
drop the connection.
```

<a id="sym-2089197"></a>

## nghttp2_session_want_write

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3736 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_want_write(nghttp2_session * session)
```

Комментарий исходника

```
@function

Returns nonzero value if |session| wants to send data to the remote
peer.

If both `nghttp2_session_want_read()` and
`nghttp2_session_want_write()` return 0, the application should
drop the connection.
```

<a id="sym-2089198"></a>

## nghttp2_session_get_stream_user_data

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3751 · prototype

```
NGHTTP2_EXTERN void * nghttp2_session_get_stream_user_data(nghttp2_session * session,int32_t stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089199"></a>

## nghttp2_session_set_stream_user_data

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3773 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_set_stream_user_data(nghttp2_session * session,int32_t stream_id,void * stream_user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089200"></a>

## nghttp2_session_set_user_data

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3783 · prototype

```
NGHTTP2_EXTERN void nghttp2_session_set_user_data(nghttp2_session * session,void * user_data)
```

Комментарий исходника

```
@function

Sets |user_data| to |session|, overwriting the existing user data
specified in `nghttp2_session_client_new()`, or
`nghttp2_session_server_new()`.
```

<a id="sym-2089201"></a>

## nghttp2_session_get_outbound_queue_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3793 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_session_get_outbound_queue_size(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089202"></a>

## nghttp2_session_get_stream_effective_recv_data_length

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3809 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_stream_effective_recv_data_length(nghttp2_session * session,int32_t stream_id)
```

Комментарий исходника

```
@function

Returns the number of DATA payload in bytes received without
WINDOW_UPDATE transmission for the stream |stream_id|.  The local
(receive) window size can be adjusted by
`nghttp2_submit_window_update()`.  This function takes into account
that and returns effective data length.  In particular, if the
local window size is reduced by submitting negative
window_size_increment with `nghttp2_submit_window_update()`, this
function returns the number of bytes less than actually received.

This function returns -1 if it fails.
```

<a id="sym-2089203"></a>

## nghttp2_session_get_stream_effective_local_window_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3829 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_stream_effective_local_window_size(nghttp2_session * session,int32_t stream_id)
```

Комментарий исходника

```
@function

Returns the local (receive) window size for the stream |stream_id|.
The local window size can be adjusted by
`nghttp2_submit_window_update()`.  This function takes into account
that and returns effective window size.

This function does not take into account the amount of received
data from the remote endpoint.  Use
`nghttp2_session_get_stream_local_window_size()` to know the amount
of data the remote endpoint can send without receiving stream level
WINDOW_UPDATE frame.  Note that each stream is still subject to the
connection level flow control.

This function returns -1 if it fails.
```

<a id="sym-2089204"></a>

## nghttp2_session_get_stream_local_window_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3844 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_stream_local_window_size(nghttp2_session * session,int32_t stream_id)
```

Комментарий исходника

```
@function

Returns the amount of flow-controlled payload (e.g., DATA) that the
remote endpoint can send without receiving stream level
WINDOW_UPDATE frame.  It is also subject to the connection level
flow control.  So the actual amount of data to send is
min(`nghttp2_session_get_stream_local_window_size()`,
`nghttp2_session_get_local_window_size()`).

This function returns -1 if it fails.
```

<a id="sym-2089205"></a>

## nghttp2_session_get_effective_recv_data_length

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3862 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_effective_recv_data_length(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089206"></a>

## nghttp2_session_get_effective_local_window_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3882 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_effective_local_window_size(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089207"></a>

## nghttp2_session_get_local_window_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3896 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_local_window_size(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089208"></a>

## nghttp2_session_get_stream_remote_window_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3912 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_stream_remote_window_size(nghttp2_session * session,int32_t stream_id)
```

Комментарий исходника

```
@function

Returns the remote window size for a given stream |stream_id|.

This is the amount of flow-controlled payload (e.g., DATA) that the
local endpoint can send without stream level WINDOW_UPDATE.  There
is also connection level flow control, so the effective size of
payload that the local endpoint can actually send is
min(`nghttp2_session_get_stream_remote_window_size()`,
`nghttp2_session_get_remote_window_size()`).

This function returns -1 if it fails.
```

<a id="sym-2089209"></a>

## nghttp2_session_get_remote_window_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3923 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_remote_window_size(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089210"></a>

## nghttp2_session_get_stream_local_close

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3932 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_get_stream_local_close(nghttp2_session * session,int32_t stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089211"></a>

## nghttp2_session_get_stream_remote_close

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3942 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_get_stream_remote_close(nghttp2_session * session,int32_t stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089212"></a>

## nghttp2_session_get_hd_inflate_dynamic_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3952 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_session_get_hd_inflate_dynamic_table_size(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089213"></a>

## nghttp2_session_get_hd_deflate_dynamic_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3961 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_session_get_hd_deflate_dynamic_table_size(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089214"></a>

## nghttp2_session_terminate_session

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 3989 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_terminate_session(nghttp2_session * session,uint32_t error_code)
```

Комментарий исходника

```
@function

Signals the session so that the connection should be terminated.

The last stream ID is the minimum value between the stream ID of a
stream for which :type:`nghttp2_on_frame_recv_callback` was called
most recently and the last stream ID we have sent to the peer
previously.

The |error_code| is the error code of this GOAWAY frame.  The
pre-defined error code is one of :enum:`nghttp2_error_code`.

After the transmission, both `nghttp2_session_want_read()` and
`nghttp2_session_want_write()` return 0.

This function should be called when the connection should be
terminated after sending GOAWAY.  If the remaining streams should
be processed after GOAWAY, use `nghttp2_submit_goaway()` instead.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089215"></a>

## nghttp2_session_terminate_session2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4018 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_terminate_session2(nghttp2_session * session,int32_t last_stream_id,uint32_t error_code)
```

Комментарий исходника

```
@function

Signals the session so that the connection should be terminated.

This function behaves like `nghttp2_session_terminate_session()`,
but the last stream ID can be specified by the application for fine
grained control of stream.  The HTTP/2 specification does not allow
last_stream_id to be increased.  So the actual value sent as
last_stream_id is the minimum value between the given
|last_stream_id| and the last_stream_id we have previously sent to
the peer.

The |last_stream_id| is peer's stream ID or 0.  So if |session| is
initialized as client, |last_stream_id| must be even or 0.  If
|session| is initialized as server, |last_stream_id| must be odd or
0.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |last_stream_id| is invalid.
```

<a id="sym-2089216"></a>

## nghttp2_submit_shutdown_notice

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4057 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_shutdown_notice(nghttp2_session * session)
```

Комментарий исходника

```
@function

Signals to the client that the server started graceful shutdown
procedure.

This function is only usable for server.  If this function is
called with client side session, this function returns
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`.

To gracefully shutdown HTTP/2 session, server should call this
function to send GOAWAY with last_stream_id (1u << 31) - 1.  And
after some delay (e.g., 1 RTT), send another GOAWAY with the stream
ID that the server has some processing using
`nghttp2_submit_goaway()`.  See also
`nghttp2_session_get_last_proc_stream_id()`.

Unlike `nghttp2_submit_goaway()`, this function just sends GOAWAY
and does nothing more.  This is a mere indication to the client
that session shutdown is imminent.  The application should call
`nghttp2_submit_goaway()` with appropriate last_stream_id after
this call.

If one or more GOAWAY frame have been already sent by either
`nghttp2_submit_goaway()` or `nghttp2_session_terminate_session()`,
this function has no effect.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    The |session| is initialized as client.
```

<a id="sym-2089217"></a>

## nghttp2_session_get_remote_settings

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4066 · prototype

```
NGHTTP2_EXTERN uint32_t nghttp2_session_get_remote_settings(nghttp2_session * session,nghttp2_settings_id id)
```

Комментарий исходника

```
@function

Returns the value of SETTINGS |id| notified by a remote endpoint.
The |id| must be one of values defined in
:enum:`nghttp2_settings_id`.
```

<a id="sym-2089218"></a>

## nghttp2_session_get_local_settings

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4076 · prototype

```
NGHTTP2_EXTERN uint32_t nghttp2_session_get_local_settings(nghttp2_session * session,nghttp2_settings_id id)
```

Комментарий исходника

```
@function

Returns the value of SETTINGS |id| of local endpoint acknowledged
by the remote endpoint.  The |id| must be one of the values defined
in :enum:`nghttp2_settings_id`.
```

<a id="sym-2089219"></a>

## nghttp2_session_set_next_stream_id

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4095 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_set_next_stream_id(nghttp2_session * session,int32_t next_stream_id)
```

Комментарий исходника

```
@function

Tells the |session| that next stream ID is |next_stream_id|.  The
|next_stream_id| must be equal or greater than the value returned
by `nghttp2_session_get_next_stream_id()`.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |next_stream_id| is strictly less than the value
    `nghttp2_session_get_next_stream_id()` returns; or
    |next_stream_id| is invalid (e.g., even integer for client, or
    odd integer for server).
```

<a id="sym-2089220"></a>

## nghttp2_session_get_next_stream_id

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4106 · prototype

```
NGHTTP2_EXTERN uint32_t nghttp2_session_get_next_stream_id(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089221"></a>

## nghttp2_session_consume

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4131 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_consume(nghttp2_session * session,int32_t stream_id,size_t size)
```

Комментарий исходника

```
@function

Tells the |session| that |size| bytes for a stream denoted by
|stream_id| were consumed by application and are ready to
WINDOW_UPDATE.  The consumed bytes are counted towards both
connection and stream level WINDOW_UPDATE (see
`nghttp2_session_consume_connection()` and
`nghttp2_session_consume_stream()` to update consumption
independently).  This function is intended to be used without
automatic window update (see
`nghttp2_option_set_no_auto_window_update()`).

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |stream_id| is 0.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    Automatic WINDOW_UPDATE is not disabled.
```

<a id="sym-2089222"></a>

## nghttp2_session_consume_connection

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4150 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_consume_connection(nghttp2_session * session,size_t size)
```

Комментарий исходника

```
@function

Like `nghttp2_session_consume()`, but this only tells library that
|size| bytes were consumed only for connection level.  Note that
HTTP/2 maintains connection and stream level flow control windows
independently.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    Automatic WINDOW_UPDATE is not disabled.
```

<a id="sym-2089223"></a>

## nghttp2_session_consume_stream

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4171 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_consume_stream(nghttp2_session * session,int32_t stream_id,size_t size)
```

Комментарий исходника

```
@function

Like `nghttp2_session_consume()`, but this only tells library that
|size| bytes were consumed only for stream denoted by |stream_id|.
Note that HTTP/2 maintains connection and stream level flow control
windows independently.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |stream_id| is 0.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    Automatic WINDOW_UPDATE is not disabled.
```

<a id="sym-2089224"></a>

## nghttp2_session_change_stream_priority

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4217 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_change_stream_priority(nghttp2_session * session,int32_t stream_id,const nghttp2_priority_spec * pri_spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089225"></a>

## nghttp2_session_create_idle_stream

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4275 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_create_idle_stream(nghttp2_session * session,int32_t stream_id,const nghttp2_priority_spec * pri_spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089226"></a>

## nghttp2_session_upgrade

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4325 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_upgrade(nghttp2_session * session,const uint8_t * settings_payload,size_t settings_payloadlen,void * stream_user_data)
```

Комментарий исходника

```
@function

.. warning::

  This function is deprecated in favor of
  `nghttp2_session_upgrade2()`, because this function lacks the
  parameter to tell the library the request method used in the
  original HTTP request.  This information is required for client
  to validate actual response body length against content-length
  header field (see `nghttp2_option_set_no_http_messaging()`).  If
  HEAD is used in request, the length of response body must be 0
  regardless of value included in content-length header field.

Performs post-process of HTTP Upgrade request.  This function can
be called from both client and server, but the behavior is very
different in each other.

If called from client side, the |settings_payload| must be the
value sent in ``HTTP2-Settings`` header field and must be decoded
by base64url decoder.  The |settings_payloadlen| is the length of
|settings_payload|.  The |settings_payload| is unpacked and its
setting values will be submitted using `nghttp2_submit_settings()`.
This means that the client application code does not need to submit
SETTINGS by itself.  The stream with stream ID=1 is opened and the
|stream_user_data| is used for its stream_user_data.  The opened
stream becomes half-closed (local) state.

If called from server side, the |settings_payload| must be the
value received in ``HTTP2-Settings`` header field and must be
decoded by base64url decoder.  The |settings_payloadlen| is the
length of |settings_payload|.  It is treated as if the SETTINGS
frame with that payload is received.  Thus, callback functions for
the reception of SETTINGS frame will be invoked.  The stream with
stream ID=1 is opened.  The |stream_user_data| is ignored.  The
opened stream becomes half-closed (remote).

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |settings_payload| is badly formed.
:enum:`nghttp2_error.NGHTTP2_ERR_PROTO`
    The stream ID 1 is already used or closed; or is not available.
```

<a id="sym-2089227"></a>

## nghttp2_session_upgrade2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4369 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_upgrade2(nghttp2_session * session,const uint8_t * settings_payload,size_t settings_payloadlen,int head_request,void * stream_user_data)
```

Комментарий исходника

```
@function

Performs post-process of HTTP Upgrade request.  This function can
be called from both client and server, but the behavior is very
different in each other.

If called from client side, the |settings_payload| must be the
value sent in ``HTTP2-Settings`` header field and must be decoded
by base64url decoder.  The |settings_payloadlen| is the length of
|settings_payload|.  The |settings_payload| is unpacked and its
setting values will be submitted using `nghttp2_submit_settings()`.
This means that the client application code does not need to submit
SETTINGS by itself.  The stream with stream ID=1 is opened and the
|stream_user_data| is used for its stream_user_data.  The opened
stream becomes half-closed (local) state.

If called from server side, the |settings_payload| must be the
value received in ``HTTP2-Settings`` header field and must be
decoded by base64url decoder.  The |settings_payloadlen| is the
length of |settings_payload|.  It is treated as if the SETTINGS
frame with that payload is received.  Thus, callback functions for
the reception of SETTINGS frame will be invoked.  The stream with
stream ID=1 is opened.  The |stream_user_data| is ignored.  The
opened stream becomes half-closed (remote).

If the request method is HEAD, pass nonzero value to
|head_request|.  Otherwise, pass 0.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |settings_payload| is badly formed.
:enum:`nghttp2_error.NGHTTP2_ERR_PROTO`
    The stream ID 1 is already used or closed; or is not available.
```

<a id="sym-2089228"></a>

## nghttp2_pack_settings_payload

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4401 · prototype

```
NGHTTP2_EXTERN ssize_t nghttp2_pack_settings_payload(uint8_t * buf,size_t buflen,const nghttp2_settings_entry * iv,size_t niv)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_pack_settings_payload2()` instead.

Serializes the SETTINGS values |iv| in the |buf|.  The size of the
|buf| is specified by |buflen|.  The number of entries in the |iv|
array is given by |niv|.  The required space in |buf| for the |niv|
entries is ``6*niv`` bytes and if the given buffer is too small, an
error is returned.  This function is used mainly for creating a
SETTINGS payload to be sent with the ``HTTP2-Settings`` header
field in an HTTP Upgrade request.  The data written in |buf| is NOT
base64url encoded and the application is responsible for encoding.

This function returns the number of bytes written in |buf|, or one
of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |iv| contains duplicate settings ID or invalid value.

:enum:`nghttp2_error.NGHTTP2_ERR_INSUFF_BUFSIZE`
    The provided |buflen| size is too small to hold the output.
```

<a id="sym-2089229"></a>

## nghttp2_pack_settings_payload2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4427 · prototype

```
NGHTTP2_EXTERN nghttp2_ssize nghttp2_pack_settings_payload2(uint8_t * buf,size_t buflen,const nghttp2_settings_entry * iv,size_t niv)
```

Комментарий исходника

```
@function

Serializes the SETTINGS values |iv| in the |buf|.  The size of the
|buf| is specified by |buflen|.  The number of entries in the |iv|
array is given by |niv|.  The required space in |buf| for the |niv|
entries is ``6*niv`` bytes and if the given buffer is too small, an
error is returned.  This function is used mainly for creating a
SETTINGS payload to be sent with the ``HTTP2-Settings`` header
field in an HTTP Upgrade request.  The data written in |buf| is NOT
base64url encoded and the application is responsible for encoding.

This function returns the number of bytes written in |buf|, or one
of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |iv| contains duplicate settings ID or invalid value.

:enum:`nghttp2_error.NGHTTP2_ERR_INSUFF_BUFSIZE`
    The provided |buflen| size is too small to hold the output.
```

<a id="sym-2089230"></a>

## nghttp2_strerror

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4436 · prototype

```
NGHTTP2_EXTERN const char * nghttp2_strerror(int lib_error_code)
```

Комментарий исходника

```
@function

Returns string describing the |lib_error_code|.  The
|lib_error_code| must be one of the :enum:`nghttp2_error`.
```

<a id="sym-2089231"></a>

## nghttp2_http2_strerror

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4446 · prototype

```
NGHTTP2_EXTERN const char * nghttp2_http2_strerror(uint32_t error_code)
```

Комментарий исходника

```
@function

Returns string representation of HTTP/2 error code |error_code|
(e.g., ``PROTOCOL_ERROR`` is returned if ``error_code ==
NGHTTP2_PROTOCOL_ERROR``).  If string representation is unknown for
given |error_code|, this function returns string ``unknown``.
```

<a id="sym-2089232"></a>

## nghttp2_priority_spec_init

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4464 · prototype

```
NGHTTP2_EXTERN void nghttp2_priority_spec_init(nghttp2_priority_spec * pri_spec,int32_t stream_id,int32_t weight,int exclusive)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  :rfc:`7540` priorities are deprecated by
  :rfc:`9113`.  Consider migrating to :rfc:`9218` extensible
  prioritization scheme.

Initializes |pri_spec| with the |stream_id| of the stream to depend
on with |weight| and its exclusive flag.  If |exclusive| is
nonzero, exclusive flag is set.

The |weight| must be in [:macro:`NGHTTP2_MIN_WEIGHT`,
:macro:`NGHTTP2_MAX_WEIGHT`], inclusive.
```

<a id="sym-2089233"></a>

## nghttp2_priority_spec_default_init

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4482 · prototype

```
NGHTTP2_EXTERN void nghttp2_priority_spec_default_init(nghttp2_priority_spec * pri_spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089234"></a>

## nghttp2_priority_spec_check_default

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4496 · prototype

```
NGHTTP2_EXTERN int nghttp2_priority_spec_check_default(const nghttp2_priority_spec * pri_spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089235"></a>

## nghttp2_submit_request

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4585 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_submit_request(nghttp2_session * session,const nghttp2_priority_spec * pri_spec,const nghttp2_nv * nva,size_t nvlen,const nghttp2_data_provider * data_prd,void * stream_user_data)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_submit_request2()` instead.

Submits HEADERS frame and optionally one or more DATA frames.

The |pri_spec| is a deprecated priority specification of this
request.  ``NULL`` means the default priority (see
`nghttp2_priority_spec_default_init()`).  To specify the priority,
use `nghttp2_priority_spec_init()`.  If |pri_spec| is not ``NULL``,
this function will copy its data members.

The ``pri_spec->weight`` must be in [:macro:`NGHTTP2_MIN_WEIGHT`,
:macro:`NGHTTP2_MAX_WEIGHT`], inclusive.  If ``pri_spec->weight``
is strictly less than :macro:`NGHTTP2_MIN_WEIGHT`, it becomes
:macro:`NGHTTP2_MIN_WEIGHT`.  If it is strictly greater than
:macro:`NGHTTP2_MAX_WEIGHT`, it becomes
:macro:`NGHTTP2_MAX_WEIGHT`.

If
:enum:`nghttp2_settings_id.NGHTTP2_SETTINGS_NO_RFC7540_PRIORITIES`
of value of 1 is received by a remote endpoint, |pri_spec| is
ignored, and treated as if ``NULL`` is specified.

The |nva| is an array of name/value pair :type:`nghttp2_nv` with
|nvlen| elements.  The application is responsible to include
required pseudo-header fields (header field whose name starts with
":") in |nva| and must place pseudo-headers before regular header
fields.

This function creates copies of all name/value pairs in |nva|.  It
also lower-cases all names in |nva|.  The order of elements in
|nva| is preserved.  For header fields with
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME` and
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_VALUE` are set,
header field name and value are not copied respectively.  With
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME`, application
is responsible to pass header field name in lowercase.  The
application should maintain the references to them until
:type:`nghttp2_on_frame_send_callback` or
:type:`nghttp2_on_frame_not_send_callback` is called.

HTTP/2 specification has requirement about header fields in the
request HEADERS.  See the specification for more details.

If |data_prd| is not ``NULL``, it provides data which will be sent
in subsequent DATA frames.  In this case, a method that allows
request message bodies
(https://tools.ietf.org/html/rfc7231#section-4) must be specified
with ``:method`` key in |nva| (e.g. ``POST``).  This function does
not take ownership of the |data_prd|.  The function copies the
members of the |data_prd|.  If |data_prd| is ``NULL``, HEADERS have
END_STREAM set.  The |stream_user_data| is data associated to the
stream opened by this request and can be an arbitrary pointer,
which can be retrieved later by
`nghttp2_session_get_stream_user_data()`.

This function returns assigned stream ID if it succeeds, or one of
the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_STREAM_ID_NOT_AVAILABLE`
    No stream ID is available because maximum stream ID was
    reached.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    Trying to depend on itself (new stream ID equals
    ``pri_spec->stream_id``).
:enum:`nghttp2_error.NGHTTP2_ERR_PROTO`
    The |session| is server session.

.. warning::

  This function returns assigned stream ID if it succeeds.  But
  that stream is not created yet.  The application must not submit
  frame to that stream ID before
  :type:`nghttp2_before_frame_send_callback` is called for this
  frame.  This means `nghttp2_session_get_stream_user_data()` does
  not work before the callback.  But
  `nghttp2_session_set_stream_user_data()` handles this situation
  specially, and it can set data to a stream during this period.
```

<a id="sym-2089236"></a>

## nghttp2_submit_request2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4676 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_submit_request2(nghttp2_session * session,const nghttp2_priority_spec * pri_spec,const nghttp2_nv * nva,size_t nvlen,const nghttp2_data_provider2 * data_prd,void * stream_user_data)
```

Комментарий исходника

```
@function

Submits HEADERS frame and optionally one or more DATA frames.

The |pri_spec| is a deprecated priority specification of this
request.  ``NULL`` means the default priority (see
`nghttp2_priority_spec_default_init()`).  To specify the priority,
use `nghttp2_priority_spec_init()`.  If |pri_spec| is not ``NULL``,
this function will copy its data members.  In the future release
after the end of 2024, this function will ignore |pri_spec| and
behave as if ``NULL`` is given.

The ``pri_spec->weight`` must be in [:macro:`NGHTTP2_MIN_WEIGHT`,
:macro:`NGHTTP2_MAX_WEIGHT`], inclusive.  If ``pri_spec->weight``
is strictly less than :macro:`NGHTTP2_MIN_WEIGHT`, it becomes
:macro:`NGHTTP2_MIN_WEIGHT`.  If it is strictly greater than
:macro:`NGHTTP2_MAX_WEIGHT`, it becomes
:macro:`NGHTTP2_MAX_WEIGHT`.

If
:enum:`nghttp2_settings_id.NGHTTP2_SETTINGS_NO_RFC7540_PRIORITIES`
of value of 1 is received by a remote endpoint, |pri_spec| is
ignored, and treated as if ``NULL`` is specified.

The |nva| is an array of name/value pair :type:`nghttp2_nv` with
|nvlen| elements.  The application is responsible to include
required pseudo-header fields (header field whose name starts with
":") in |nva| and must place pseudo-headers before regular header
fields.

This function creates copies of all name/value pairs in |nva|.  It
also lower-cases all names in |nva|.  The order of elements in
|nva| is preserved.  For header fields with
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME` and
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_VALUE` are set,
header field name and value are not copied respectively.  With
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME`, application
is responsible to pass header field name in lowercase.  The
application should maintain the references to them until
:type:`nghttp2_on_frame_send_callback` or
:type:`nghttp2_on_frame_not_send_callback` is called.

HTTP/2 specification has requirement about header fields in the
request HEADERS.  See the specification for more details.

If |data_prd| is not ``NULL``, it provides data which will be sent
in subsequent DATA frames.  In this case, a method that allows
request message bodies
(https://tools.ietf.org/html/rfc7231#section-4) must be specified
with ``:method`` key in |nva| (e.g. ``POST``).  This function does
not take ownership of the |data_prd|.  The function copies the
members of the |data_prd|.  If |data_prd| is ``NULL``, HEADERS have
END_STREAM set.  The |stream_user_data| is data associated to the
stream opened by this request and can be an arbitrary pointer,
which can be retrieved later by
`nghttp2_session_get_stream_user_data()`.

This function returns assigned stream ID if it succeeds, or one of
the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_STREAM_ID_NOT_AVAILABLE`
    No stream ID is available because maximum stream ID was
    reached.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    Trying to depend on itself (new stream ID equals
    ``pri_spec->stream_id``).
:enum:`nghttp2_error.NGHTTP2_ERR_PROTO`
    The |session| is server session.

.. warning::

  This function returns assigned stream ID if it succeeds.  But
  that stream is not created yet.  The application must not submit
  frame to that stream ID before
  :type:`nghttp2_before_frame_send_callback` is called for this
  frame.  This means `nghttp2_session_get_stream_user_data()` does
  not work before the callback.  But
  `nghttp2_session_set_stream_user_data()` handles this situation
  specially, and it can set data to a stream during this period.
```

<a id="sym-2089237"></a>

## nghttp2_submit_response

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4751 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_response(nghttp2_session * session,int32_t stream_id,const nghttp2_nv * nva,size_t nvlen,const nghttp2_data_provider * data_prd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089238"></a>

## nghttp2_submit_response2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4822 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_response2(nghttp2_session * session,int32_t stream_id,const nghttp2_nv * nva,size_t nvlen,const nghttp2_data_provider2 * data_prd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089239"></a>

## nghttp2_submit_trailer

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4878 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_trailer(nghttp2_session * session,int32_t stream_id,const nghttp2_nv * nva,size_t nvlen)
```

Комментарий исходника

```
@function

Submits trailer fields HEADERS against the stream |stream_id|.

The |nva| is an array of name/value pair :type:`nghttp2_nv` with
|nvlen| elements.  The application must not include pseudo-header
fields (headers whose names starts with ":") in |nva|.

This function creates copies of all name/value pairs in |nva|.  It
also lower-cases all names in |nva|.  The order of elements in
|nva| is preserved.  For header fields with
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME` and
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_VALUE` are set,
header field name and value are not copied respectively.  With
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME`, application
is responsible to pass header field name in lowercase.  The
application should maintain the references to them until
:type:`nghttp2_on_frame_send_callback` or
:type:`nghttp2_on_frame_not_send_callback` is called.

For server, trailer fields must follow response HEADERS or response
DATA without END_STREAM flat set.  The library does not enforce
this requirement, and applications should do this for themselves.
If `nghttp2_submit_trailer()` is called before any response HEADERS
submission (usually by `nghttp2_submit_response2()`), the content
of |nva| will be sent as response headers, which will result in
error.

This function has the same effect with `nghttp2_submit_headers()`,
with flags = :enum:`nghttp2_flag.NGHTTP2_FLAG_END_STREAM` and both
pri_spec and stream_user_data to NULL.

To submit trailer fields after `nghttp2_submit_response2()` is
called, the application has to specify
:type:`nghttp2_data_provider2` to `nghttp2_submit_response2()`.
Inside of :type:`nghttp2_data_source_read_callback2`, when setting
:enum:`nghttp2_data_flag.NGHTTP2_DATA_FLAG_EOF`, also set
:enum:`nghttp2_data_flag.NGHTTP2_DATA_FLAG_NO_END_STREAM`.  After
that, the application can send trailer fields using
`nghttp2_submit_trailer()`.  `nghttp2_submit_trailer()` can be used
inside :type:`nghttp2_data_source_read_callback2`.

This function returns 0 if it succeeds and |stream_id| is -1.
Otherwise, this function returns 0 if it succeeds, or one of the
following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |stream_id| is 0.
```

<a id="sym-2089240"></a>

## nghttp2_submit_headers

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 4977 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_submit_headers(nghttp2_session * session,uint8_t flags,int32_t stream_id,const nghttp2_priority_spec * pri_spec,const nghttp2_nv * nva,size_t nvlen,void * stream_user_data)
```

Комментарий исходника

```
@function

Submits HEADERS frame. The |flags| is bitwise OR of the
following values:

* :enum:`nghttp2_flag.NGHTTP2_FLAG_END_STREAM`

If |flags| includes :enum:`nghttp2_flag.NGHTTP2_FLAG_END_STREAM`,
this frame has END_STREAM flag set.

The library handles the CONTINUATION frame internally and it
correctly sets END_HEADERS to the last sequence of the PUSH_PROMISE
or CONTINUATION frame.

If the |stream_id| is -1, this frame is assumed as request (i.e.,
request HEADERS frame which opens new stream).  In this case, the
assigned stream ID will be returned.  Otherwise, specify stream ID
in |stream_id|.

The |pri_spec| is a deprecated priority specification of this
request.  ``NULL`` means the default priority (see
`nghttp2_priority_spec_default_init()`).  To specify the priority,
use `nghttp2_priority_spec_init()`.  If |pri_spec| is not ``NULL``,
this function will copy its data members.  In the future release
after the end of 2024, this function will ignore |pri_spec| and
behave as if ``NULL`` is given.

The ``pri_spec->weight`` must be in [:macro:`NGHTTP2_MIN_WEIGHT`,
:macro:`NGHTTP2_MAX_WEIGHT`], inclusive.  If ``pri_spec->weight``
is strictly less than :macro:`NGHTTP2_MIN_WEIGHT`, it becomes
:macro:`NGHTTP2_MIN_WEIGHT`.  If it is strictly greater than
:macro:`NGHTTP2_MAX_WEIGHT`, it becomes :macro:`NGHTTP2_MAX_WEIGHT`.

If
:enum:`nghttp2_settings_id.NGHTTP2_SETTINGS_NO_RFC7540_PRIORITIES`
of value of 1 is received by a remote endpoint, |pri_spec| is
ignored, and treated as if ``NULL`` is specified.

The |nva| is an array of name/value pair :type:`nghttp2_nv` with
|nvlen| elements.  The application is responsible to include
required pseudo-header fields (header field whose name starts with
":") in |nva| and must place pseudo-headers before regular header
fields.

This function creates copies of all name/value pairs in |nva|.  It
also lower-cases all names in |nva|.  The order of elements in
|nva| is preserved.  For header fields with
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME` and
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_VALUE` are set,
header field name and value are not copied respectively.  With
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME`, application
is responsible to pass header field name in lowercase.  The
application should maintain the references to them until
:type:`nghttp2_on_frame_send_callback` or
:type:`nghttp2_on_frame_not_send_callback` is called.

The |stream_user_data| is a pointer to an arbitrary data which is
associated to the stream this frame will open.  Therefore it is
only used if this frame opens streams, in other words, it changes
stream state from idle or reserved to open.

This function is low-level in a sense that the application code can
specify flags directly.  For usual HTTP request,
`nghttp2_submit_request2()` is useful.  Likewise, for HTTP
response, prefer `nghttp2_submit_response2()`.

This function returns newly assigned stream ID if it succeeds and
|stream_id| is -1.  Otherwise, this function returns 0 if it
succeeds, or one of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_STREAM_ID_NOT_AVAILABLE`
    No stream ID is available because maximum stream ID was
    reached.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |stream_id| is 0; or trying to depend on itself (stream ID
    equals ``pri_spec->stream_id``).
:enum:`nghttp2_error.NGHTTP2_ERR_DATA_EXIST`
    DATA or HEADERS has been already submitted and not fully
    processed yet.  This happens if stream denoted by |stream_id|
    is in reserved state.
:enum:`nghttp2_error.NGHTTP2_ERR_PROTO`
    The |stream_id| is -1, and |session| is server session.

.. warning::

  This function returns assigned stream ID if it succeeds and
  |stream_id| is -1.  But that stream is not opened yet.  The
  application must not submit frame to that stream ID before
  :type:`nghttp2_before_frame_send_callback` is called for this
  frame.
```

<a id="sym-2089241"></a>

## nghttp2_submit_data

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5028 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_data(nghttp2_session * session,uint8_t flags,int32_t stream_id,const nghttp2_data_provider * data_prd)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_submit_data2()` instead.

Submits one or more DATA frames to the stream |stream_id|.  The
data to be sent are provided by |data_prd|.  If |flags| contains
:enum:`nghttp2_flag.NGHTTP2_FLAG_END_STREAM`, the last DATA frame
has END_STREAM flag set.

This function does not take ownership of the |data_prd|.  The
function copies the members of the |data_prd|.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_DATA_EXIST`
    DATA or HEADERS has been already submitted and not fully
    processed yet.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |stream_id| is 0.
:enum:`nghttp2_error.NGHTTP2_ERR_STREAM_CLOSED`
    The stream was already closed; or the |stream_id| is invalid.

.. note::

  Currently, only one DATA or HEADERS is allowed for a stream at a
  time.  Submitting these frames more than once before first DATA
  or HEADERS is finished results in
  :enum:`nghttp2_error.NGHTTP2_ERR_DATA_EXIST` error code.  The
  earliest callback which tells that previous frame is done is
  :type:`nghttp2_on_frame_send_callback`.  In side that callback,
  new data can be submitted using `nghttp2_submit_data()`.  Of
  course, all data except for last one must not have
  :enum:`nghttp2_flag.NGHTTP2_FLAG_END_STREAM` flag set in |flags|.
  This sounds a bit complicated, and we recommend to use
  `nghttp2_submit_request()` and `nghttp2_submit_response()` to
  avoid this cascading issue.  The experience shows that for HTTP
  use, these two functions are enough to implement both client and
  server.
```

<a id="sym-2089242"></a>

## nghttp2_submit_data2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5075 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_data2(nghttp2_session * session,uint8_t flags,int32_t stream_id,const nghttp2_data_provider2 * data_prd)
```

Комментарий исходника

```
@function

Submits one or more DATA frames to the stream |stream_id|.  The
data to be sent are provided by |data_prd|.  If |flags| contains
:enum:`nghttp2_flag.NGHTTP2_FLAG_END_STREAM`, the last DATA frame
has END_STREAM flag set.

This function does not take ownership of the |data_prd|.  The
function copies the members of the |data_prd|.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_DATA_EXIST`
    DATA or HEADERS has been already submitted and not fully
    processed yet.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |stream_id| is 0.
:enum:`nghttp2_error.NGHTTP2_ERR_STREAM_CLOSED`
    The stream was already closed; or the |stream_id| is invalid.

.. note::

  Currently, only one DATA or HEADERS is allowed for a stream at a
  time.  Submitting these frames more than once before first DATA
  or HEADERS is finished results in
  :enum:`nghttp2_error.NGHTTP2_ERR_DATA_EXIST` error code.  The
  earliest callback which tells that previous frame is done is
  :type:`nghttp2_on_frame_send_callback`.  In side that callback,
  new data can be submitted using `nghttp2_submit_data2()`.  Of
  course, all data except for last one must not have
  :enum:`nghttp2_flag.NGHTTP2_FLAG_END_STREAM` flag set in |flags|.
  This sounds a bit complicated, and we recommend to use
  `nghttp2_submit_request2()` and `nghttp2_submit_response2()` to
  avoid this cascading issue.  The experience shows that for HTTP
  use, these two functions are enough to implement both client and
  server.
```

<a id="sym-2089243"></a>

## nghttp2_submit_priority

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5122 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_priority(nghttp2_session * session,uint8_t flags,int32_t stream_id,const nghttp2_priority_spec * pri_spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089244"></a>

## nghttp2_submit_rst_stream

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5200 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_rst_stream(nghttp2_session * session,uint8_t flags,int32_t stream_id,uint32_t error_code)
```

Комментарий исходника

```
@function

Submits RST_STREAM frame to cancel/reject the stream |stream_id|
with the error code |error_code|.

The pre-defined error code is one of :enum:`nghttp2_error_code`.

The |flags| is currently ignored and should be
:enum:`nghttp2_flag.NGHTTP2_FLAG_NONE`.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |stream_id| is 0.
```

<a id="sym-2089245"></a>

## nghttp2_submit_settings

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5234 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_settings(nghttp2_session * session,uint8_t flags,const nghttp2_settings_entry * iv,size_t niv)
```

Комментарий исходника

```
@function

Stores local settings and submits SETTINGS frame.  The |iv| is the
pointer to the array of :type:`nghttp2_settings_entry`.  The |niv|
indicates the number of :type:`nghttp2_settings_entry`.

The |flags| is currently ignored and should be
:enum:`nghttp2_flag.NGHTTP2_FLAG_NONE`.

This function does not take ownership of the |iv|.  This function
copies all the elements in the |iv|.

While updating individual stream's local window size, if the window
size becomes strictly larger than NGHTTP2_MAX_WINDOW_SIZE,
RST_STREAM is issued against such a stream.

SETTINGS with :enum:`nghttp2_flag.NGHTTP2_FLAG_ACK` is
automatically submitted by the library and application could not
send it at its will.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |iv| contains invalid value (e.g., initial window size
    strictly greater than (1 << 31) - 1.
:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089246"></a>

## nghttp2_submit_push_promise

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5310 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_submit_push_promise(nghttp2_session * session,uint8_t flags,int32_t stream_id,const nghttp2_nv * nva,size_t nvlen,void * promised_stream_user_data)
```

Комментарий исходника

```
@function

Submits PUSH_PROMISE frame.

The |flags| is currently ignored.  The library handles the
CONTINUATION frame internally and it correctly sets END_HEADERS to
the last sequence of the PUSH_PROMISE or CONTINUATION frame.

The |stream_id| must be client initiated stream ID.

The |nva| is an array of name/value pair :type:`nghttp2_nv` with
|nvlen| elements.  The application is responsible to include
required pseudo-header fields (header field whose name starts with
":") in |nva| and must place pseudo-headers before regular header
fields.

This function creates copies of all name/value pairs in |nva|.  It
also lower-cases all names in |nva|.  The order of elements in
|nva| is preserved.  For header fields with
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME` and
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_VALUE` are set,
header field name and value are not copied respectively.  With
:enum:`nghttp2_nv_flag.NGHTTP2_NV_FLAG_NO_COPY_NAME`, application
is responsible to pass header field name in lowercase.  The
application should maintain the references to them until
:type:`nghttp2_on_frame_send_callback` or
:type:`nghttp2_on_frame_not_send_callback` is called.

The |promised_stream_user_data| is a pointer to an arbitrary data
which is associated to the promised stream this frame will open and
make it in reserved state.  It is available using
`nghttp2_session_get_stream_user_data()`.  The application can
access it in :type:`nghttp2_before_frame_send_callback` and
:type:`nghttp2_on_frame_send_callback` of this frame.

The client side is not allowed to use this function.

To submit response headers and data, use
`nghttp2_submit_response2()`.

This function returns assigned promised stream ID if it succeeds,
or one of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_PROTO`
    This function was invoked when |session| is initialized as
    client.
:enum:`nghttp2_error.NGHTTP2_ERR_STREAM_ID_NOT_AVAILABLE`
    No stream ID is available because maximum stream ID was
    reached.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |stream_id| is 0; The |stream_id| does not designate stream
    that peer initiated.
:enum:`nghttp2_error.NGHTTP2_ERR_STREAM_CLOSED`
    The stream was already closed; or the |stream_id| is invalid.

.. warning::

  This function returns assigned promised stream ID if it succeeds.
  As of 1.16.0, stream object for pushed resource is created when
  this function succeeds.  In that case, the application can submit
  push response for the promised frame.

  In 1.15.0 or prior versions, pushed stream is not opened yet when
  this function succeeds.  The application must not submit frame to
  that stream ID before :type:`nghttp2_before_frame_send_callback`
  is called for this frame.
```

<a id="sym-2089247"></a>

## nghttp2_submit_ping

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5339 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_ping(nghttp2_session * session,uint8_t flags,const uint8_t * opaque_data)
```

Комментарий исходника

```
@function

Submits PING frame.  You don't have to send PING back when you
received PING frame.  The library automatically submits PING frame
in this case.

The |flags| is bitwise OR of 0 or more of the following value.

* :enum:`nghttp2_flag.NGHTTP2_FLAG_ACK`

Unless `nghttp2_option_set_no_auto_ping_ack()` is used, the |flags|
should be :enum:`nghttp2_flag.NGHTTP2_FLAG_NONE`.

If the |opaque_data| is non ``NULL``, then it should point to the 8
bytes array of memory to specify opaque data to send with PING
frame.  If the |opaque_data| is ``NULL``, zero-cleared 8 bytes will
be sent as opaque data.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089248"></a>

## nghttp2_submit_goaway

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5387 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_goaway(nghttp2_session * session,uint8_t flags,int32_t last_stream_id,uint32_t error_code,const uint8_t * opaque_data,size_t opaque_data_len)
```

Комментарий исходника

```
@function

Submits GOAWAY frame with the last stream ID |last_stream_id| and
the error code |error_code|.

The pre-defined error code is one of :enum:`nghttp2_error_code`.

The |flags| is currently ignored and should be
:enum:`nghttp2_flag.NGHTTP2_FLAG_NONE`.

The |last_stream_id| is peer's stream ID or 0.  So if |session| is
initialized as client, |last_stream_id| must be even or 0.  If
|session| is initialized as server, |last_stream_id| must be odd or
0.

The HTTP/2 specification says last_stream_id must not be increased
from the value previously sent.  So the actual value sent as
last_stream_id is the minimum value between the given
|last_stream_id| and the last_stream_id previously sent to the
peer.

If the |opaque_data| is not ``NULL`` and |opaque_data_len| is not
zero, those data will be sent as additional debug data.  The
library makes a copy of the memory region pointed by |opaque_data|
with the length |opaque_data_len|, so the caller does not need to
keep this memory after the return of this function.  If the
|opaque_data_len| is 0, the |opaque_data| could be ``NULL``.

After successful transmission of GOAWAY, following things happen.
All incoming streams having strictly more than |last_stream_id| are
closed.  All incoming HEADERS which starts new stream are simply
ignored.  After all active streams are handled, both
`nghttp2_session_want_read()` and `nghttp2_session_want_write()`
return 0 and the application can close session.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |opaque_data_len| is too large; the |last_stream_id| is
    invalid.
```

<a id="sym-2089249"></a>

## nghttp2_session_get_last_proc_stream_id

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5405 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_session_get_last_proc_stream_id(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089250"></a>

## nghttp2_session_check_request_allowed

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5424 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_check_request_allowed(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089251"></a>

## nghttp2_session_check_server_session

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5432 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_check_server_session(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089252"></a>

## nghttp2_submit_window_update

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5472 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_window_update(nghttp2_session * session,uint8_t flags,int32_t stream_id,int32_t window_size_increment)
```

Комментарий исходника

```
@function

Submits WINDOW_UPDATE frame.

The |flags| is currently ignored and should be
:enum:`nghttp2_flag.NGHTTP2_FLAG_NONE`.

The |stream_id| is the stream ID to send this WINDOW_UPDATE.  To
send connection level WINDOW_UPDATE, specify 0 to |stream_id|.

If the |window_size_increment| is positive, the WINDOW_UPDATE with
that value as window_size_increment is queued.  If the
|window_size_increment| is larger than the received bytes from the
remote endpoint, the local window size is increased by that
difference.  If the sole purpose is to increase the local window
size, consider to use `nghttp2_session_set_local_window_size()`.

If the |window_size_increment| is negative, the local window size
is decreased by -|window_size_increment|.  If automatic
WINDOW_UPDATE is enabled
(`nghttp2_option_set_no_auto_window_update()`), and the library
decided that the WINDOW_UPDATE should be submitted, then
WINDOW_UPDATE is queued with the current received bytes count.  If
the sole purpose is to decrease the local window size, consider to
use `nghttp2_session_set_local_window_size()`.

If the |window_size_increment| is 0, the function does nothing and
returns 0.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_FLOW_CONTROL`
    The local window size overflow or gets negative.
:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089253"></a>

## nghttp2_session_set_local_window_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5512 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_set_local_window_size(nghttp2_session * session,uint8_t flags,int32_t stream_id,int32_t window_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089254"></a>

## nghttp2_submit_extension

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5554 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_extension(nghttp2_session * session,uint8_t type,uint8_t flags,int32_t stream_id,void * payload)
```

Комментарий исходника

```
@function

Submits extension frame.

Application can pass arbitrary frame flags and stream ID in |flags|
and |stream_id| respectively.  The |payload| is opaque pointer, and
it can be accessible though ``frame->ext.payload`` in
:type:`nghttp2_pack_extension_callback2`.  The library will not own
passed |payload| pointer.

The application must set :type:`nghttp2_pack_extension_callback2`
using `nghttp2_session_callbacks_set_pack_extension_callback2()`.

The application should retain the memory pointed by |payload| until
the transmission of extension frame is done (which is indicated by
:type:`nghttp2_on_frame_send_callback`), or transmission fails
(which is indicated by :type:`nghttp2_on_frame_not_send_callback`).
If application does not touch this memory region after packing it
into a wire format, application can free it inside
:type:`nghttp2_pack_extension_callback2`.

The standard HTTP/2 frame cannot be sent with this function, so
|type| must be strictly grater than 0x9.  Otherwise, this function
will fail with error code
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    If :type:`nghttp2_pack_extension_callback2` is not set.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    If  |type| specifies  standard  HTTP/2 frame  type.  The  frame
    types  in the  rage [0x0,  0x9], both  inclusive, are  standard
    HTTP/2 frame type, and cannot be sent using this function.
:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory
```

<a id="sym-2089255"></a>

## nghttp2_submit_altsvc

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5624 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_altsvc(nghttp2_session * session,uint8_t flags,int32_t stream_id,const uint8_t * origin,size_t origin_len,const uint8_t * field_value,size_t field_value_len)
```

Комментарий исходника

```
@function

Submits ALTSVC frame.

ALTSVC frame is a non-critical extension to HTTP/2, and defined in
`RFC 7383 <https://tools.ietf.org/html/rfc7838#section-4>`_.

The |flags| is currently ignored and should be
:enum:`nghttp2_flag.NGHTTP2_FLAG_NONE`.

The |origin| points to the origin this alternative service is
associated with.  The |origin_len| is the length of the origin.  If
|stream_id| is 0, the origin must be specified.  If |stream_id| is
not zero, the origin must be empty (in other words, |origin_len|
must be 0).

The ALTSVC frame is only usable from server side.  If this function
is invoked with client side session, this function returns
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    The function is called from client side session
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The sum of |origin_len| and |field_value_len| is larger than
    16382; or |origin_len| is 0 while |stream_id| is 0; or
    |origin_len| is not 0 while |stream_id| is not 0.
```

<a id="sym-2089256"></a>

## nghttp2_submit_origin

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5701 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_origin(nghttp2_session * session,uint8_t flags,const nghttp2_origin_entry * ov,size_t nov)
```

Комментарий исходника

```
@function

Submits ORIGIN frame.

ORIGIN frame is a non-critical extension to HTTP/2 and defined by
`RFC 8336 <https://tools.ietf.org/html/rfc8336>`_.

The |flags| is currently ignored and should be
:enum:`nghttp2_flag.NGHTTP2_FLAG_NONE`.

The |ov| points to the array of origins.  The |nov| specifies the
number of origins included in |ov|.  This function creates copies
of all elements in |ov|.

The ORIGIN frame is only usable by a server.  If this function is
invoked with client side session, this function returns
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`.

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    The function is called from client side session.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    There are too many origins, or an origin is too large to fit
    into a default frame payload.
```

<a id="sym-2089257"></a>

## nghttp2_submit_priority_update

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5768 · prototype

```
NGHTTP2_EXTERN int nghttp2_submit_priority_update(nghttp2_session * session,uint8_t flags,int32_t stream_id,const uint8_t * field_value,size_t field_value_len)
```

Комментарий исходника

```
@function

Submits PRIORITY_UPDATE frame.

PRIORITY_UPDATE frame is a non-critical extension to HTTP/2, and
defined in :rfc:`9218#section-7.1`.

The |flags| is currently ignored and should be
:enum:`nghttp2_flag.NGHTTP2_FLAG_NONE`.

The |stream_id| is the ID of stream which is prioritized.  The
|field_value| points to the Priority field value.  The
|field_value_len| is the length of the Priority field value.

If this function is called by server,
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE` is returned.

If
:enum:`nghttp2_settings_id.NGHTTP2_SETTINGS_NO_RFC7540_PRIORITIES`
of value of 0 is received by a remote endpoint (or it is omitted),
this function does nothing and returns 0.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    The function is called from server side session
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    The |field_value_len| is larger than 16380; or |stream_id| is
    0.
```

<a id="sym-2089258"></a>

## nghttp2_session_change_extpri_stream_priority

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5804 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_change_extpri_stream_priority(nghttp2_session * session,int32_t stream_id,const nghttp2_extpri * extpri,int ignore_client_signal)
```

Комментарий исходника

```
@function

Changes the priority of the existing stream denoted by |stream_id|.
The new priority is |extpri|.  This function is meant to be used by
server for :rfc:`9218` extensible prioritization scheme.

If |session| is initialized as client, this function returns
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`.  For client, use
`nghttp2_submit_priority_update()` instead.

If :member:`extpri->urgency <nghttp2_extpri.urgency>` is out of
bound, it is set to :macro:`NGHTTP2_EXTPRI_URGENCY_LOW`.

If |ignore_client_signal| is nonzero, server starts to ignore
client priority signals for this stream.

If
:enum:`nghttp2_settings_id.NGHTTP2_SETTINGS_NO_RFC7540_PRIORITIES`
of value of 1 is not submitted via `nghttp2_submit_settings()`,
this function does nothing and returns 0.

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    The |session| is initialized as client.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    |stream_id| is zero; or a stream denoted by |stream_id| is not
    found.
```

<a id="sym-2089259"></a>

## nghttp2_session_get_extpri_stream_priority

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5833 · prototype

```
NGHTTP2_EXTERN int nghttp2_session_get_extpri_stream_priority(nghttp2_session * session,nghttp2_extpri * extpri,int32_t stream_id)
```

Комментарий исходника

```
@function

Stores the stream priority of the existing stream denoted by
|stream_id| in the object pointed by |extpri|.  This function is
meant to be used by server for :rfc:`9218` extensible
prioritization scheme.

If |session| is initialized as client, this function returns
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`.

If
:enum:`nghttp2_settings_id.NGHTTP2_SETTINGS_NO_RFC7540_PRIORITIES`
of value of 1 is not submitted via `nghttp2_submit_settings()`,
this function does nothing and returns 0.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_STATE`
    The |session| is initialized as client.
:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    |stream_id| is zero; or a stream denoted by |stream_id| is not
    found.
```

<a id="sym-2089260"></a>

## nghttp2_extpri_parse_priority

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5853 · prototype

```
NGHTTP2_EXTERN int nghttp2_extpri_parse_priority(nghttp2_extpri * extpri,const uint8_t * value,size_t len)
```

Комментарий исходника

```
@function

Parses Priority header field value pointed by |value| of length
|len|, and stores the result in the object pointed by |extpri|.
Priority header field is defined in :rfc:`9218`.

This function does not initialize the object pointed by |extpri|
before storing the result.  It only assigns the values that the
parser correctly extracted to fields.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_INVALID_ARGUMENT`
    Failed to parse the header field value.
```

<a id="sym-2089261"></a>

## nghttp2_nv_compare_name

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5866 · prototype

```
NGHTTP2_EXTERN int nghttp2_nv_compare_name(const nghttp2_nv * lhs,const nghttp2_nv * rhs)
```

Комментарий исходника

```
@function

Compares ``lhs->name`` of length ``lhs->namelen`` bytes and
``rhs->name`` of length ``rhs->namelen`` bytes.  Returns negative
integer if ``lhs->name`` is found to be less than ``rhs->name``; or
returns positive integer if ``lhs->name`` is found to be greater
than ``rhs->name``; or returns 0 otherwise.
```

<a id="sym-2089262"></a>

## nghttp2_select_next_protocol

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5928 · prototype

```
NGHTTP2_EXTERN int nghttp2_select_next_protocol(unsigned char ** out,unsigned char * outlen,const unsigned char * in,unsigned int inlen)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_select_alpn` instead.

A helper function for dealing with ALPN in server side.  The |in|
contains peer's protocol list in preferable order.  The format of
|in| is length-prefixed and not null-terminated.  For example,
``h2`` and ``http/1.1`` stored in |in| like this::

    in[0] = 2
    in[1..2] = "h2"
    in[3] = 8
    in[4..11] = "http/1.1"
    inlen = 12

The selection algorithm is as follows:

1. If peer's list contains HTTP/2 protocol the library supports,
   it is selected and returns 1. The following step is not taken.

2. If peer's list contains ``http/1.1``, this function selects
   ``http/1.1`` and returns 0.  The following step is not taken.

3. This function selects nothing and returns -1 (So called
   non-overlap case).  In this case, |out| and |outlen| are left
   untouched.

Selecting ``h2`` means that ``h2`` is written into |*out| and its
length (which is 2) is assigned to |*outlen|.

For ALPN, refer to https://tools.ietf.org/html/rfc7301

To use this method you should do something like::

    static int alpn_select_proto_cb(SSL* ssl,
                                    const unsigned char **out,
                                    unsigned char *outlen,
                                    const unsigned char *in,
                                    unsigned int inlen,
                                    void *arg)
    {
        int rv;
        rv = nghttp2_select_next_protocol((unsigned char**)out, outlen,
                                          in, inlen);
        if (rv == -1) {
            return SSL_TLSEXT_ERR_NOACK;
        }
        if (rv == 1) {
            ((MyType*)arg)->http2_selected = 1;
        }
        return SSL_TLSEXT_ERR_OK;
    }
    ...
    SSL_CTX_set_alpn_select_cb(ssl_ctx, alpn_select_proto_cb, my_obj);
```

<a id="sym-2089263"></a>

## nghttp2_select_alpn

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 5987 · prototype

```
NGHTTP2_EXTERN int nghttp2_select_alpn(const unsigned char ** out,unsigned char * outlen,const unsigned char * in,unsigned int inlen)
```

Комментарий исходника

```
@function

A helper function for dealing with ALPN in server side.  The |in|
contains peer's protocol list in preferable order.  The format of
|in| is length-prefixed and not null-terminated.  For example,
``h2`` and ``http/1.1`` stored in |in| like this::

    in[0] = 2
    in[1..2] = "h2"
    in[3] = 8
    in[4..11] = "http/1.1"
    inlen = 12

The selection algorithm is as follows:

1. If peer's list contains HTTP/2 protocol the library supports,
   it is selected and returns 1. The following step is not taken.

2. If peer's list contains ``http/1.1``, this function selects
   ``http/1.1`` and returns 0.  The following step is not taken.

3. This function selects nothing and returns -1 (So called
   non-overlap case).  In this case, |out| and |outlen| are left
   untouched.

Selecting ``h2`` means that ``h2`` is written into |*out| and its
length (which is 2) is assigned to |*outlen|.

For ALPN, refer to https://tools.ietf.org/html/rfc7301

To use this method you should do something like::

    static int alpn_select_proto_cb(SSL* ssl,
                                    const unsigned char **out,
                                    unsigned char *outlen,
                                    const unsigned char *in,
                                    unsigned int inlen,
                                    void *arg)
    {
        int rv;
        rv = nghttp2_select_alpn(out, outlen, in, inlen);
        if (rv == -1) {
            return SSL_TLSEXT_ERR_NOACK;
        }
        if (rv == 1) {
            ((MyType*)arg)->http2_selected = 1;
        }
        return SSL_TLSEXT_ERR_OK;
    }
    ...
    SSL_CTX_set_alpn_select_cb(ssl_ctx, alpn_select_proto_cb, my_obj);
```

<a id="sym-2089264"></a>

## nghttp2_version

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6001 · prototype

```
NGHTTP2_EXTERN nghttp2_info * nghttp2_version(int least_version)
```

Комментарий исходника

```
@function

Returns a pointer to a nghttp2_info struct with version information
about the run-time library in use.  The |least_version| argument
can be set to a 24 bit numerical value for the least accepted
version number and if the condition is not met, this function will
return a ``NULL``.  Pass in 0 to skip the version checking.
```

<a id="sym-2089265"></a>

## nghttp2_is_fatal

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6009 · prototype

```
NGHTTP2_EXTERN int nghttp2_is_fatal(int lib_error_code)
```

Комментарий исходника

```
@function

Returns nonzero if the :type:`nghttp2_error` library error code
|lib_error| is fatal.
```

<a id="sym-2089266"></a>

## nghttp2_check_header_name

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6020 · prototype

```
NGHTTP2_EXTERN int nghttp2_check_header_name(const uint8_t * name,size_t len)
```

Комментарий исходника

```
@function

Returns nonzero if HTTP header field name |name| of length |len| is
valid according to http://tools.ietf.org/html/rfc7230#section-3.2

Because this is a header field name in HTTP2, the upper cased alphabet
is treated as error.
```

<a id="sym-2089267"></a>

## nghttp2_check_header_value

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6032 · prototype

```
NGHTTP2_EXTERN int nghttp2_check_header_value(const uint8_t * value,size_t len)
```

Комментарий исходника

```
@function

Returns nonzero if HTTP header field value |value| of length |len|
is valid according to
http://tools.ietf.org/html/rfc7230#section-3.2

This function is considered obsolete, and application should
consider to use `nghttp2_check_header_value_rfc9113()` instead.
```

<a id="sym-2089268"></a>

## nghttp2_check_header_value_rfc9113

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6042 · prototype

```
NGHTTP2_EXTERN int nghttp2_check_header_value_rfc9113(const uint8_t * value,size_t len)
```

Комментарий исходника

```
@function

Returns nonzero if HTTP header field value |value| of length |len|
is valid according to
http://tools.ietf.org/html/rfc7230#section-3.2, plus
https://datatracker.ietf.org/doc/html/rfc9113#section-8.2.1
```

<a id="sym-2089269"></a>

## nghttp2_check_method

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6053 · prototype

```
NGHTTP2_EXTERN int nghttp2_check_method(const uint8_t * value,size_t len)
```

Комментарий исходника

```
@function

Returns nonzero if the |value| which is supposed to be the value of
the :method header field is valid according to
https://datatracker.ietf.org/doc/html/rfc7231#section-4 and
https://datatracker.ietf.org/doc/html/rfc7230#section-3.2.6
```

<a id="sym-2089270"></a>

## nghttp2_check_path

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6067 · prototype

```
NGHTTP2_EXTERN int nghttp2_check_path(const uint8_t * value,size_t len)
```

Комментарий исходника

```
@function

Returns nonzero if the |value| which is supposed to be the value of
the :path header field is valid according to
https://datatracker.ietf.org/doc/html/rfc7540#section-8.1.2.3

|value| is valid if it merely consists of the allowed characters.
In particular, it does not check whether |value| follows the syntax
of path.  The allowed characters are all characters valid by
`nghttp2_check_header_value` minus SPC and HT.
```

<a id="sym-2089271"></a>

## nghttp2_check_authority

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6086 · prototype

```
NGHTTP2_EXTERN int nghttp2_check_authority(const uint8_t * value,size_t len)
```

Комментарий исходника

```
@function

Returns nonzero if the |value| which is supposed to be the value of the
:authority or host header field is valid according to
https://tools.ietf.org/html/rfc3986#section-3.2

Note that :authority and host field values are not authority.  They
do not include userinfo in RFC 3986, see
https://datatracker.ietf.org/doc/html/rfc3986#section-3.2.2, that
is, it does not include '@'.  This function treats '@' as a valid
character.

|value| is valid if it merely consists of the allowed characters.
In particular, it does not check whether |value| follows the syntax
of authority.
```

<a id="sym-2089272"></a>

## nghttp2_hd_deflate_new

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6116 · prototype

```
NGHTTP2_EXTERN int nghttp2_hd_deflate_new(nghttp2_hd_deflater ** deflater_ptr,size_t max_deflate_dynamic_table_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089273"></a>

## nghttp2_hd_deflate_new2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6135 · prototype

```
NGHTTP2_EXTERN int nghttp2_hd_deflate_new2(nghttp2_hd_deflater ** deflater_ptr,size_t max_deflate_dynamic_table_size,nghttp2_mem * mem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089274"></a>

## nghttp2_hd_deflate_del

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6144 · prototype

```
NGHTTP2_EXTERN void nghttp2_hd_deflate_del(nghttp2_hd_deflater * deflater)
```

Комментарий исходника

```
@function

Deallocates any resources allocated for |deflater|.
```

<a id="sym-2089275"></a>

## nghttp2_hd_deflate_change_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6170 · prototype

```
NGHTTP2_EXTERN int nghttp2_hd_deflate_change_table_size(nghttp2_hd_deflater * deflater,size_t settings_max_dynamic_table_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089276"></a>

## nghttp2_hd_deflate_hd

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6205 · prototype

```
NGHTTP2_EXTERN ssize_t nghttp2_hd_deflate_hd(nghttp2_hd_deflater * deflater,uint8_t * buf,size_t buflen,const nghttp2_nv * nva,size_t nvlen)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_hd_deflate_hd2()` instead.

Deflates the |nva|, which has the |nvlen| name/value pairs, into
the |buf| of length |buflen|.

If |buf| is not large enough to store the deflated header block,
this function fails with
:enum:`nghttp2_error.NGHTTP2_ERR_INSUFF_BUFSIZE`.  The caller
should use `nghttp2_hd_deflate_bound()` to know the upper bound of
buffer size required to deflate given header name/value pairs.

Once this function fails, subsequent call of this function always
returns :enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`.

After this function returns, it is safe to delete the |nva|.

This function returns the number of bytes written to |buf| if it
succeeds, or one of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`
    Deflation process has failed.
:enum:`nghttp2_error.NGHTTP2_ERR_INSUFF_BUFSIZE`
    The provided |buflen| size is too small to hold the output.
```

<a id="sym-2089277"></a>

## nghttp2_hd_deflate_hd2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6240 · prototype

```
NGHTTP2_EXTERN nghttp2_ssize nghttp2_hd_deflate_hd2(nghttp2_hd_deflater * deflater,uint8_t * buf,size_t buflen,const nghttp2_nv * nva,size_t nvlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089278"></a>

## nghttp2_hd_deflate_hd_vec

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6276 · prototype

```
NGHTTP2_EXTERN ssize_t nghttp2_hd_deflate_hd_vec(nghttp2_hd_deflater * deflater,const nghttp2_vec * vec,size_t veclen,const nghttp2_nv * nva,size_t nvlen)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_hd_deflate_hd_vec2()` instead.

Deflates the |nva|, which has the |nvlen| name/value pairs, into
the |veclen| size of buf vector |vec|.  The each size of buffer
must be set in len field of :type:`nghttp2_vec`.  If and only if
one chunk is filled up completely, next chunk will be used.  If
|vec| is not large enough to store the deflated header block, this
function fails with
:enum:`nghttp2_error.NGHTTP2_ERR_INSUFF_BUFSIZE`.  The caller
should use `nghttp2_hd_deflate_bound()` to know the upper bound of
buffer size required to deflate given header name/value pairs.

Once this function fails, subsequent call of this function always
returns :enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`.

After this function returns, it is safe to delete the |nva|.

This function returns the number of bytes written to |vec| if it
succeeds, or one of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`
    Deflation process has failed.
:enum:`nghttp2_error.NGHTTP2_ERR_INSUFF_BUFSIZE`
    The provided |buflen| size is too small to hold the output.
```

<a id="sym-2089279"></a>

## nghttp2_hd_deflate_hd_vec2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6312 · prototype

```
NGHTTP2_EXTERN nghttp2_ssize nghttp2_hd_deflate_hd_vec2(nghttp2_hd_deflater * deflater,const nghttp2_vec * vec,size_t veclen,const nghttp2_nv * nva,size_t nvlen)
```

Комментарий исходника

```
@function

Deflates the |nva|, which has the |nvlen| name/value pairs, into
the |veclen| size of buf vector |vec|.  The each size of buffer
must be set in len field of :type:`nghttp2_vec`.  If and only if
one chunk is filled up completely, next chunk will be used.  If
|vec| is not large enough to store the deflated header block, this
function fails with
:enum:`nghttp2_error.NGHTTP2_ERR_INSUFF_BUFSIZE`.  The caller
should use `nghttp2_hd_deflate_bound()` to know the upper bound of
buffer size required to deflate given header name/value pairs.

Once this function fails, subsequent call of this function always
returns :enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`.

After this function returns, it is safe to delete the |nva|.

This function returns the number of bytes written to |vec| if it
succeeds, or one of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`
    Deflation process has failed.
:enum:`nghttp2_error.NGHTTP2_ERR_INSUFF_BUFSIZE`
    The provided |buflen| size is too small to hold the output.
```

<a id="sym-2089280"></a>

## nghttp2_hd_deflate_bound

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6322 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_hd_deflate_bound(nghttp2_hd_deflater * deflater,const nghttp2_nv * nva,size_t nvlen)
```

Комментарий исходника

```
@function

Returns an upper bound on the compressed size after deflation of
|nva| of length |nvlen|.
```

<a id="sym-2089281"></a>

## nghttp2_hd_deflate_get_num_table_entries

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6334 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_hd_deflate_get_num_table_entries(nghttp2_hd_deflater * deflater)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089282"></a>

## nghttp2_hd_deflate_get_table_entry

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6348 · prototype

```
NGHTTP2_EXTERN const nghttp2_nv * nghttp2_hd_deflate_get_table_entry(nghttp2_hd_deflater * deflater,size_t idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089283"></a>

## nghttp2_hd_deflate_get_dynamic_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6357 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_hd_deflate_get_dynamic_table_size(nghttp2_hd_deflater * deflater)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089284"></a>

## nghttp2_hd_deflate_get_max_dynamic_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6366 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_hd_deflate_get_max_dynamic_table_size(nghttp2_hd_deflater * deflater)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089285"></a>

## nghttp2_hd_inflate_new

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6390 · prototype

```
NGHTTP2_EXTERN int nghttp2_hd_inflate_new(nghttp2_hd_inflater ** inflater_ptr)
```

Комментарий исходника

```
@function

Initializes |*inflater_ptr| for inflating name/values pairs.

If this function fails, |*inflater_ptr| is left untouched.

This function returns 0 if it succeeds, or one of the following
negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
```

<a id="sym-2089286"></a>

## nghttp2_hd_inflate_new2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6407 · prototype

```
NGHTTP2_EXTERN int nghttp2_hd_inflate_new2(nghttp2_hd_inflater ** inflater_ptr,nghttp2_mem * mem)
```

Комментарий исходника

```
@function

Like `nghttp2_hd_inflate_new()`, but with additional custom memory
allocator specified in the |mem|.

The |mem| can be ``NULL`` and the call is equivalent to
`nghttp2_hd_inflate_new()`.

This function does not take ownership |mem|.  The application is
responsible for freeing |mem|.

The library code does not refer to |mem| pointer after this
function returns, so the application can safely free it.
```

<a id="sym-2089287"></a>

## nghttp2_hd_inflate_del

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6415 · prototype

```
NGHTTP2_EXTERN void nghttp2_hd_inflate_del(nghttp2_hd_inflater * inflater)
```

Комментарий исходника

```
@function

Deallocates any resources allocated for |inflater|.
```

<a id="sym-2089288"></a>

## nghttp2_hd_inflate_change_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6444 · prototype

```
NGHTTP2_EXTERN int nghttp2_hd_inflate_change_table_size(nghttp2_hd_inflater * inflater,size_t settings_max_dynamic_table_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089289"></a>

## nghttp2_hd_inflate_hd

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6550 · prototype

```
NGHTTP2_EXTERN ssize_t nghttp2_hd_inflate_hd(nghttp2_hd_inflater * inflater,nghttp2_nv * nv_out,int * inflate_flags,uint8_t * in,size_t inlen,int in_final)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_hd_inflate_hd2()` instead.

Inflates name/value block stored in |in| with length |inlen|.  This
function performs decompression.  For each successful emission of
header name/value pair,
:enum:`nghttp2_hd_inflate_flag.NGHTTP2_HD_INFLATE_EMIT` is set in
|*inflate_flags| and name/value pair is assigned to the |nv_out|
and the function returns.  The caller must not free the members of
|nv_out|.

The |nv_out| may include pointers to the memory region in the |in|.
The caller must retain the |in| while the |nv_out| is used.

The application should call this function repeatedly until the
``(*inflate_flags) & NGHTTP2_HD_INFLATE_FINAL`` is nonzero and
return value is non-negative.  This means the all input values are
processed successfully.  Then the application must call
`nghttp2_hd_inflate_end_headers()` to prepare for the next header
block input.

The caller can feed complete compressed header block.  It also can
feed it in several chunks.  The caller must set |in_final| to
nonzero if the given input is the last block of the compressed
header.

This function returns the number of bytes processed if it succeeds,
or one of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`
    Inflation process has failed.
:enum:`nghttp2_error.NGHTTP2_ERR_BUFFER_ERROR`
    The header field name or value is too large.

Example follows::

    int inflate_header_block(nghttp2_hd_inflater *hd_inflater,
                             uint8_t *in, size_t inlen, int final)
    {
        ssize_t rv;

        for(;;) {
            nghttp2_nv nv;
            int inflate_flags = 0;

            rv = nghttp2_hd_inflate_hd(hd_inflater, &nv, &inflate_flags,
                                       in, inlen, final);

            if(rv < 0) {
                fprintf(stderr, "inflate failed with error code %zd", rv);
                return -1;
            }

            in += rv;
            inlen -= rv;

            if(inflate_flags & NGHTTP2_HD_INFLATE_EMIT) {
                fwrite(nv.name, nv.namelen, 1, stderr);
                fprintf(stderr, ": ");
                fwrite(nv.value, nv.valuelen, 1, stderr);
                fprintf(stderr, "\n");
            }
            if(inflate_flags & NGHTTP2_HD_INFLATE_FINAL) {
                nghttp2_hd_inflate_end_headers(hd_inflater);
                break;
            }
            if((inflate_flags & NGHTTP2_HD_INFLATE_EMIT) == 0 &&
               inlen == 0) {
               break;
            }
        }

        return 0;
    }
```

<a id="sym-2089290"></a>

## nghttp2_hd_inflate_hd2

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6645 · prototype

```
NGHTTP2_EXTERN ssize_t nghttp2_hd_inflate_hd2(nghttp2_hd_inflater * inflater,nghttp2_nv * nv_out,int * inflate_flags,const uint8_t * in,size_t inlen,int in_final)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  Use `nghttp2_hd_inflate_hd3()` instead.

Inflates name/value block stored in |in| with length |inlen|.  This
function performs decompression.  For each successful emission of
header name/value pair,
:enum:`nghttp2_hd_inflate_flag.NGHTTP2_HD_INFLATE_EMIT` is set in
|*inflate_flags| and name/value pair is assigned to the |nv_out|
and the function returns.  The caller must not free the members of
|nv_out|.

The |nv_out| may include pointers to the memory region in the |in|.
The caller must retain the |in| while the |nv_out| is used.

The application should call this function repeatedly until the
``(*inflate_flags) & NGHTTP2_HD_INFLATE_FINAL`` is nonzero and
return value is non-negative.  If that happens, all given input
data (|inlen| bytes) are processed successfully.  Then the
application must call `nghttp2_hd_inflate_end_headers()` to prepare
for the next header block input.

In other words, if |in_final| is nonzero, and this function returns
|inlen|, you can assert that
:enum:`nghttp2_hd_inflate_final.NGHTTP2_HD_INFLATE_FINAL` is set in
|*inflate_flags|.

The caller can feed complete compressed header block.  It also can
feed it in several chunks.  The caller must set |in_final| to
nonzero if the given input is the last block of the compressed
header.

This function returns the number of bytes processed if it succeeds,
or one of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`
    Inflation process has failed.
:enum:`nghttp2_error.NGHTTP2_ERR_BUFFER_ERROR`
    The header field name or value is too large.

Example follows::

    int inflate_header_block(nghttp2_hd_inflater *hd_inflater,
                             uint8_t *in, size_t inlen, int final)
    {
        ssize_t rv;

        for(;;) {
            nghttp2_nv nv;
            int inflate_flags = 0;

            rv = nghttp2_hd_inflate_hd2(hd_inflater, &nv, &inflate_flags,
                                        in, inlen, final);

            if(rv < 0) {
                fprintf(stderr, "inflate failed with error code %zd", rv);
                return -1;
            }

            in += rv;
            inlen -= rv;

            if(inflate_flags & NGHTTP2_HD_INFLATE_EMIT) {
                fwrite(nv.name, nv.namelen, 1, stderr);
                fprintf(stderr, ": ");
                fwrite(nv.value, nv.valuelen, 1, stderr);
                fprintf(stderr, "\n");
            }
            if(inflate_flags & NGHTTP2_HD_INFLATE_FINAL) {
                nghttp2_hd_inflate_end_headers(hd_inflater);
                break;
            }
            if((inflate_flags & NGHTTP2_HD_INFLATE_EMIT) == 0 &&
               inlen == 0) {
               break;
            }
        }

        return 0;
    }
```

<a id="sym-2089291"></a>

## nghttp2_hd_inflate_hd3

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6736 · prototype

```
NGHTTP2_EXTERN nghttp2_ssize nghttp2_hd_inflate_hd3(nghttp2_hd_inflater * inflater,nghttp2_nv * nv_out,int * inflate_flags,const uint8_t * in,size_t inlen,int in_final)
```

Комментарий исходника

```
@function

Inflates name/value block stored in |in| with length |inlen|.  This
function performs decompression.  For each successful emission of
header name/value pair,
:enum:`nghttp2_hd_inflate_flag.NGHTTP2_HD_INFLATE_EMIT` is set in
|*inflate_flags| and name/value pair is assigned to the |nv_out|
and the function returns.  The caller must not free the members of
|nv_out|.

The |nv_out| may include pointers to the memory region in the |in|.
The caller must retain the |in| while the |nv_out| is used.

The application should call this function repeatedly until the
``(*inflate_flags) & NGHTTP2_HD_INFLATE_FINAL`` is nonzero and
return value is non-negative.  If that happens, all given input
data (|inlen| bytes) are processed successfully.  Then the
application must call `nghttp2_hd_inflate_end_headers()` to prepare
for the next header block input.

In other words, if |in_final| is nonzero, and this function returns
|inlen|, you can assert that
:enum:`nghttp2_hd_inflate_final.NGHTTP2_HD_INFLATE_FINAL` is set in
|*inflate_flags|.

The caller can feed complete compressed header block.  It also can
feed it in several chunks.  The caller must set |in_final| to
nonzero if the given input is the last block of the compressed
header.

This function returns the number of bytes processed if it succeeds,
or one of the following negative error codes:

:enum:`nghttp2_error.NGHTTP2_ERR_NOMEM`
    Out of memory.
:enum:`nghttp2_error.NGHTTP2_ERR_HEADER_COMP`
    Inflation process has failed.
:enum:`nghttp2_error.NGHTTP2_ERR_BUFFER_ERROR`
    The header field name or value is too large.

Example follows::

    int inflate_header_block(nghttp2_hd_inflater *hd_inflater,
                             uint8_t *in, size_t inlen, int final)
    {
        nghttp2_ssize rv;

        for(;;) {
            nghttp2_nv nv;
            int inflate_flags = 0;

            rv = nghttp2_hd_inflate_hd3(hd_inflater, &nv, &inflate_flags,
                                        in, inlen, final);

            if(rv < 0) {
                fprintf(stderr, "inflate failed with error code %td", rv);
                return -1;
            }

            in += rv;
            inlen -= rv;

            if(inflate_flags & NGHTTP2_HD_INFLATE_EMIT) {
                fwrite(nv.name, nv.namelen, 1, stderr);
                fprintf(stderr, ": ");
                fwrite(nv.value, nv.valuelen, 1, stderr);
                fprintf(stderr, "\n");
            }
            if(inflate_flags & NGHTTP2_HD_INFLATE_FINAL) {
                nghttp2_hd_inflate_end_headers(hd_inflater);
                break;
            }
            if((inflate_flags & NGHTTP2_HD_INFLATE_EMIT) == 0 &&
               inlen == 0) {
               break;
            }
        }

        return 0;
    }
```

<a id="sym-2089292"></a>

## nghttp2_hd_inflate_end_headers

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6749 · prototype

```
NGHTTP2_EXTERN int nghttp2_hd_inflate_end_headers(nghttp2_hd_inflater * inflater)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089293"></a>

## nghttp2_hd_inflate_get_num_table_entries

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6759 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_hd_inflate_get_num_table_entries(nghttp2_hd_inflater * inflater)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089294"></a>

## nghttp2_hd_inflate_get_table_entry

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6773 · prototype

```
NGHTTP2_EXTERN const nghttp2_nv * nghttp2_hd_inflate_get_table_entry(nghttp2_hd_inflater * inflater,size_t idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089295"></a>

## nghttp2_hd_inflate_get_dynamic_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6782 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_hd_inflate_get_dynamic_table_size(nghttp2_hd_inflater * inflater)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089296"></a>

## nghttp2_hd_inflate_get_max_dynamic_table_size

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6791 · prototype

```
NGHTTP2_EXTERN size_t nghttp2_hd_inflate_get_max_dynamic_table_size(nghttp2_hd_inflater * inflater)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089297"></a>

## nghttp2_session_find_stream

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6817 · prototype

```
NGHTTP2_EXTERN nghttp2_stream * nghttp2_session_find_stream(nghttp2_session * session,int32_t stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089298"></a>

## nghttp2_stream_get_state

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6863 · prototype

```
NGHTTP2_EXTERN nghttp2_stream_proto_state nghttp2_stream_get_state(nghttp2_stream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089299"></a>

## nghttp2_session_get_root_stream

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6879 · prototype

```
NGHTTP2_EXTERN nghttp2_stream * nghttp2_session_get_root_stream(nghttp2_session * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089300"></a>

## nghttp2_stream_get_parent

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6895 · prototype

```
NGHTTP2_EXTERN nghttp2_stream * nghttp2_stream_get_parent(nghttp2_stream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089301"></a>

## nghttp2_stream_get_stream_id

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6897 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_stream_get_stream_id(nghttp2_stream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089302"></a>

## nghttp2_stream_get_next_sibling

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6913 · prototype

```
NGHTTP2_EXTERN nghttp2_stream * nghttp2_stream_get_next_sibling(nghttp2_stream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089303"></a>

## nghttp2_stream_get_previous_sibling

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6929 · prototype

```
NGHTTP2_EXTERN nghttp2_stream * nghttp2_stream_get_previous_sibling(nghttp2_stream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089304"></a>

## nghttp2_stream_get_first_child

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6945 · prototype

```
NGHTTP2_EXTERN nghttp2_stream * nghttp2_stream_get_first_child(nghttp2_stream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089305"></a>

## nghttp2_stream_get_weight

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6960 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_stream_get_weight(nghttp2_stream * stream)
```

Комментарий исходника

```
@function

.. warning::

  Deprecated.  :rfc:`7540` priorities are deprecated by
  :rfc:`9113`.  Consider migrating to :rfc:`9218` extensible
  prioritization scheme.  In the future release after the end of
  2024, this function will always return
  :macro:`NGHTTP2_DEFAULT_WEIGHT`.

Returns dependency weight to the parent stream of |stream|.
```

<a id="sym-2089306"></a>

## nghttp2_stream_get_sum_dependency_weight

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 6975 · prototype

```
NGHTTP2_EXTERN int32_t nghttp2_stream_get_sum_dependency_weight(nghttp2_stream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089307"></a>

## nghttp2_set_debug_vprintf_callback

Source/ThirdParty/nghttp2/1.64.0/include/nghttp2/nghttp2.h, строка 7010 · prototype

```
NGHTTP2_EXTERN void nghttp2_set_debug_vprintf_callback(nghttp2_debug_vprintf_callback debug_vprintf_callback)
```

Комментарий исходника

```
@function

Sets a debug output callback called by the library when built with
``DEBUGBUILD`` macro defined.  If this option is not used, debug
log is written into standard error output.

For builds without ``DEBUGBUILD`` macro defined, this function is
noop.

Note that building with ``DEBUGBUILD`` may cause significant
performance penalty to libnghttp2 because of extra processing.  It
should be used for debugging purpose only.

.. Warning::

  Building with ``DEBUGBUILD`` may cause significant performance
  penalty to libnghttp2 because of extra processing.  It should be
  used for debugging purpose only.  We write this two times because
  this is important.
```

<a id="sym-2089308"></a>

## nv::bitsSet

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 13 · function

```
uint nv::bitsSet(uint8 x)
```

AST · строки 13–19

```
14 Объявляет — uint count = 0;
15 Цикл — for(; x != 0; x >>= 1)
16   Обновляет count операцией += с (x & 1)
18 Возвращает count
```

<a id="sym-2089309"></a>

## nv::bitsSet

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 23 · function

```
uint nv::bitsSet(uint32 x,int bits)
```

AST · строки 23–29

```
24 Объявляет — uint count = 0;
25 Цикл — for(; x != 0 && bits != 0; x >>= 1, bits--)
26   Обновляет count операцией += с (x & 1)
28 Возвращает count
```

<a id="sym-2089310"></a>

## nv::BitArray::BitArray

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 38 · function

```
nv::BitArray::BitArray()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2089311"></a>

## nv::BitArray::BitArray

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 41 · function

```
nv::BitArray::BitArray(uint sz)
```

Передаёт управление resize с аргументами sz. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает resize(sz)
```

<a id="sym-2089312"></a>

## nv::BitArray::size

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 47 · function

```
uint nv::BitArray::size() const
```

AST · строки 47–47

```
47 Возвращает m_size
```

<a id="sym-2089313"></a>

## nv::BitArray::clear

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 50 · function

```
void nv::BitArray::clear()
```

Передаёт управление resize с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает resize(0)
```

<a id="sym-2089314"></a>

## nv::BitArray::resize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 53 · function

```
void nv::BitArray::resize(uint sz)
```

AST · строки 53–57

```
55 Записывает в m_size значение sz
56 Вызывает m_bitArray.resize( (m_size + 7) >> 3 )
```

<a id="sym-2089315"></a>

## nv::BitArray::bitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 60 · function

```
bool nv::BitArray::bitAt(uint b) const
```

AST · строки 60–64

```
62 Вызывает nvDebugCheck( b < m_size )
63 Возвращает (m_bitArray[b >> 3] & (1 << (b & 7))) != 0
```

<a id="sym-2089316"></a>

## nv::BitArray::setBitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 67 · function

```
void nv::BitArray::setBitAt(uint b)
```

AST · строки 67–71

```
69 Вызывает nvDebugCheck( b < m_size )
70 Обновляет m_bitArray[b >> 3] операцией |= с (1 << (b & 7))
```

<a id="sym-2089317"></a>

## nv::BitArray::clearBitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 74 · function

```
void nv::BitArray::clearBitAt(uint b)
```

AST · строки 74–78

```
76 Вызывает nvDebugCheck( b < m_size )
77 Обновляет m_bitArray[b >> 3] операцией &= с ~(1 << (b & 7))
```

<a id="sym-2089318"></a>

## nv::BitArray::clearAll

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 81 · function

```
void nv::BitArray::clearAll()
```

AST · строки 81–84

```
83 Вызывает memset(m_bitArray.unsecureBuffer(), 0, m_bitArray.size())
```

<a id="sym-2089319"></a>

## nv::BitArray::setAll

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 87 · function

```
void nv::BitArray::setAll()
```

AST · строки 87–90

```
89 Вызывает memset(m_bitArray.unsecureBuffer(), 0xFF, m_bitArray.size())
```

<a id="sym-2089320"></a>

## nv::BitArray::toggleAll

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 93 · function

```
void nv::BitArray::toggleAll()
```

AST · строки 93–99

```
95 Объявляет — const uint byte_num = m_bitArray.size();
96 Цикл — for(uint b = 0; b < byte_num; b++)
97   Обновляет m_bitArray[b] операцией ^= с 0xFF
```

<a id="sym-2089321"></a>

## nv::BitArray::byteAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 102 · function

```
const uint8 & nv::BitArray::byteAt(uint index) const
```

Возвращает результат индексирования m_bitArray значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_bitArray.

Границы Ctags · строки 102–105

```
104 Возвращает m_bitArray[index]
```

<a id="sym-2089322"></a>

## nv::BitArray::setByteAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 108 · function

```
void nv::BitArray::setByteAt(uint index,uint8 b)
```

AST · строки 108–111

```
110 Записывает в m_bitArray[index] значение b
```

<a id="sym-2089323"></a>

## nv::BitArray::countSetBits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 114 · function

```
uint nv::BitArray::countSetBits() const
```

AST · строки 114–129

```
116 Объявляет — const uint num = m_bitArray.size();
117 Если ( num == 0 )
118   Возвращает 0
121 Объявляет — uint count = 0;
122 Цикл — for(uint i = 0; i < num - 1; i++)
123   Обновляет count операцией += с bitsSet(m_bitArray[i])
125 Обновляет count операцией += с bitsSet(m_bitArray[num-1], m_size & 0x7)
128 Возвращает count
```

<a id="sym-2089324"></a>

## nv::BitArray::countClearBits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 132 · function

```
uint nv::BitArray::countClearBits() const
```

AST · строки 132–147

```
134 Объявляет — const uint num = m_bitArray.size();
135 Если ( num == 0 )
136   Возвращает 0
139 Объявляет — uint count = 0;
140 Цикл — for(uint i = 0; i < num - 1; i++)
141   Обновляет count операцией += с bitsSet(~m_bitArray[i])
143 Обновляет count операцией += с bitsSet(~m_bitArray[num-1], m_size & 0x7)
146 Возвращает count
```

<a id="sym-2089325"></a>

## nv::swap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/BitArray.h, строка 149 · function

```
void nv::swap(BitArray & a,BitArray & b)
```

AST · строки 149–153

```
151 Вызывает swap(a.m_size, b.m_size)
152 Вызывает swap(a.m_bitArray, b.m_bitArray)
```

<a id="sym-2089326"></a>

## PseudoIndexWrapper::PseudoIndexWrapper

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 41 · function

```
PseudoIndexWrapper::PseudoIndexWrapper(const T & container)
```

AST · строки 41–44

```
42 Вызывает nvStaticCheck(sizeof(typename T::PseudoIndex) <= sizeof(memory))
43 Операция — new (memory) typename T::PseudoIndex(container.start())
```

<a id="sym-2089327"></a>

## PseudoIndexWrapper::operator ()

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 47 · function

```
T::PseudoIndex & PseudoIndexWrapper::operator ()(const T * container)
```

Границы Ctags · строки 47–49

```
48 Возвращает *reinterpret_cast<typename T::PseudoIndex *>(memory)
```

<a id="sym-2089328"></a>

## PseudoIndexWrapper::operator ()

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 50 · function

```
const typename T::PseudoIndex & PseudoIndexWrapper::operator ()(const T * container) const
```

Границы Ctags · строки 50–52

```
51 Возвращает *reinterpret_cast<const typename T::PseudoIndex *>(memory)
```

<a id="sym-2089329"></a>

## nv::max

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 75 · function

```
const T & nv::max(const T & a,const T & b)
```

Границы Ctags · строки 75–82

```
78 Если ( a < b )
79   Возвращает b
81 Возвращает a
```

<a id="sym-2089330"></a>

## nv::min

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 86 · function

```
const T & nv::min(const T & a,const T & b)
```

Границы Ctags · строки 86–93

```
89 Если ( b < a )
90   Возвращает b
92 Возвращает a
```

<a id="sym-2089331"></a>

## nv::clamp

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 97 · function

```
const T & nv::clamp(const T & x,const T & a,const T & b)
```

Границы Ctags · строки 97–100

```
99 Возвращает min(max(x, a), b)
```

<a id="sym-2089332"></a>

## nv::swap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 104 · function

```
void nv::swap(T & a,T & b)
```

AST · строки 104–110

```
107 Объявляет — T temp = a;
108 Записывает в a значение b
109 Записывает в b значение temp
```

<a id="sym-2089333"></a>

## nv::hash::sdbm_hash

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 114 · function

```
uint nv::hash::sdbm_hash(const void * data_in,uint size,uint h=5381)
```

AST · строки 114–122

```
116 Объявляет — const uint8 * data = (const uint8 *) data_in;
117 Объявляет — uint i = 0;
118 Цикл с условием — while (i < size)
119   Записывает в h значение (h << 16) + (h << 6) - h + (uint) data[i++]
121 Возвращает h
```

<a id="sym-2089334"></a>

## nv::hash::operator ()

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 124 · function

```
uint nv::hash::operator ()(const Key & k)
```

AST · строки 124–126

```
125 Возвращает sdbm_hash(&k, sizeof(Key))
```

<a id="sym-2089335"></a>

## nv::hash::operator ()

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 130 · function

```
uint nv::hash::operator ()(int x) const
```

AST · строки 130–130

```
130 Возвращает x
```

<a id="sym-2089336"></a>

## nv::hash::operator ()

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 134 · function

```
uint nv::hash::operator ()(uint x) const
```

AST · строки 134–134

```
134 Возвращает x
```

<a id="sym-2089337"></a>

## nv::deleteAll

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 139 · function

```
void nv::deleteAll(T & container)
```

AST · строки 139–145

```
141 Цикл — for(typename T::PseudoIndex i = container.start(); !container.isDone(i); container.advance(i))
143   Операция — delete container[i]
```

<a id="sym-2089338"></a>

## nv::nextPowerOfTwo

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 154 · function

```
uint nv::nextPowerOfTwo(uint x)
```

AST · строки 154–172

```
156 Вызывает nvDebugCheck( x != 0 )
157 Ветка препроцессора — #if 1 // On modern CPUs this is as fast as using the bsr instruction.
158   Операция — x--
159   Обновляет x операцией |= с x >> 1
160   Обновляет x операцией |= с x >> 2
161   Обновляет x операцией |= с x >> 4
162   Обновляет x операцией |= с x >> 8
163   Обновляет x операцией |= с x >> 16
164   Возвращает x+1
165   Ветка препроцессора — #else
166     Объявляет — uint p = 1;
167     Цикл с условием — while( x > p )
168       Обновляет p операцией += с p
170     Возвращает p
```

<a id="sym-2089339"></a>

## nv::isPowerOfTwo

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 175 · function

```
bool nv::isPowerOfTwo(uint n)
```

AST · строки 175–178

```
177 Возвращает (n & (n-1)) == 0
```

<a id="sym-2089340"></a>

## nv::Iterator::advance

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 184 · prototype

```
void nv::Iterator::advance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089341"></a>

## nv::Iterator::isDone

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 185 · prototype

```
bool nv::Iterator::isDone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089342"></a>

## nv::Iterator::current

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 186 · prototype

```
T nv::Iterator::current()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089343"></a>

## nv::Array::Array

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 199 · function

```
nv::Array::Array()
```

AST · строки 199–201

```
199 Инициализирует — : m_buffer(NULL), m_size(0), m_buffer_size(0)
200 Пустое тело функции.
```

<a id="sym-2089344"></a>

## nv::Array::Array

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 204 · function

```
nv::Array::Array(const Array & a)
```

AST · строки 204–207

```
204 Инициализирует — : m_buffer(NULL), m_size(0), m_buffer_size(0)
206 Вызывает copy(a.m_buffer, a.m_size)
```

<a id="sym-2089345"></a>

## nv::Array::Array

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 210 · function

```
nv::Array::Array(const T * ptr,int num)
```

AST · строки 210–213

```
210 Инициализирует — : m_buffer(NULL), m_size(0), m_buffer_size(0)
212 Вызывает copy(ptr, num)
```

<a id="sym-2089346"></a>

## nv::Array::Array

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 216 · function

```
nv::Array::Array(uint capacity)
```

AST · строки 216–219

```
216 Инициализирует — : m_buffer(NULL), m_size(0), m_buffer_size(0)
218 Вызывает allocate(capacity)
```

<a id="sym-2089347"></a>

## nv::Array::~Array

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 223 · function

```
nv::Array::~Array()
```

AST · строки 223–227

```
225 Вызывает clear()
226 Вызывает allocate(0)
```

<a id="sym-2089348"></a>

## nv::Array::operator []

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 231 · function

```
const T & nv::Array::operator [](uint index) const
```

Границы Ctags · строки 231–235

```
233 Вызывает nvDebugCheck(index < m_size)
234 Возвращает m_buffer[index]
```

<a id="sym-2089349"></a>

## nv::Array::operator [] 

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 238 · function

```
T & nv::Array::operator [] (uint index)
```

Границы Ctags · строки 238–242

```
240 Вызывает nvDebugCheck(index < m_size)
241 Возвращает m_buffer[index]
```

<a id="sym-2089350"></a>

## nv::Array::size

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 246 · function

```
uint nv::Array::size() const
```

AST · строки 246–246

```
246 Возвращает m_size
```

<a id="sym-2089351"></a>

## nv::Array::count

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 249 · function

```
uint nv::Array::count() const
```

AST · строки 249–249

```
249 Возвращает m_size
```

<a id="sym-2089352"></a>

## nv::Array::buffer

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 252 · function

```
const T * nv::Array::buffer() const
```

AST · строки 252–252

```
252 Возвращает m_buffer
```

<a id="sym-2089353"></a>

## nv::Array::unsecureBuffer

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 255 · function

```
T * nv::Array::unsecureBuffer()
```

AST · строки 255–255

```
255 Возвращает m_buffer
```

<a id="sym-2089354"></a>

## nv::Array::isEmpty

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 258 · function

```
bool nv::Array::isEmpty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 258–258

```
258 Возвращает m_size == 0
```

<a id="sym-2089355"></a>

## nv::Array::isNull

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 261 · function

```
bool nv::Array::isNull() const
```

Результат определяет оператор == для левого операнда m_buffer и правого операнда NULL.

AST · строки 261–261

```
261 Возвращает m_buffer == NULL
```

<a id="sym-2089356"></a>

## nv::Array::push_back

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 265 · function

```
void nv::Array::push_back(const T & val)
```

AST · строки 265–280

```
267 Объявляет — uint new_size = m_size + 1;
269 Если (new_size > m_buffer_size)
271   Объявляет — const T copy(val);
272   Вызывает resize(new_size)
273   Записывает в m_buffer[new_size-1] значение copy
275 Иначе
277   Записывает в m_size значение new_size
278   Операция — new(m_buffer+new_size-1) T(val)
```

<a id="sym-2089357"></a>

## nv::Array::pushBack

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 281 · function

```
void nv::Array::pushBack(const T & val)
```

Передаёт управление push_back с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает push_back(val)
```

<a id="sym-2089358"></a>

## nv::Array::append

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 285 · function

```
void nv::Array::append(const T & val)
```

Передаёт управление push_back с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает push_back(val)
```

<a id="sym-2089359"></a>

## nv::Array::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 291 · function

```
Array<T> & nv::Array::operator <<(T & t)
```

Границы Ctags · строки 291–295

```
293 Вызывает push_back(t)
294 Возвращает *this
```

<a id="sym-2089360"></a>

## nv::Array::pop_back

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 298 · function

```
void nv::Array::pop_back()
```

AST · строки 298–302

```
300 Вызывает nvDebugCheck( m_size > 0 )
301 Вызывает resize( m_size - 1 )
```

<a id="sym-2089361"></a>

## nv::Array::popBack

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 303 · function

```
void nv::Array::popBack()
```

Передаёт управление pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает pop_back()
```

<a id="sym-2089362"></a>

## nv::Array::back

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 309 · function

```
const T & nv::Array::back() const
```

Границы Ctags · строки 309–313

```
311 Вызывает nvDebugCheck( m_size > 0 )
312 Возвращает m_buffer[m_size-1]
```

<a id="sym-2089363"></a>

## nv::Array::back

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 316 · function

```
T & nv::Array::back()
```

Границы Ctags · строки 316–320

```
318 Вызывает nvDebugCheck( m_size > 0 )
319 Возвращает m_buffer[m_size-1]
```

<a id="sym-2089364"></a>

## nv::Array::front

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 323 · function

```
const T & nv::Array::front() const
```

Границы Ctags · строки 323–327

```
325 Вызывает nvDebugCheck( m_size > 0 )
326 Возвращает m_buffer[0]
```

<a id="sym-2089365"></a>

## nv::Array::front

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 330 · function

```
T & nv::Array::front()
```

Границы Ctags · строки 330–334

```
332 Вызывает nvDebugCheck( m_size > 0 )
333 Возвращает m_buffer[0]
```

<a id="sym-2089366"></a>

## nv::Array::contains

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 337 · function

```
bool nv::Array::contains(const T & e) const
```

AST · строки 337–343

```
339 Цикл — for (uint i = 0; i < m_size; i++)
340   Если (m_buffer[i] == e)
340     Возвращает true
342 Возвращает false
```

<a id="sym-2089367"></a>

## nv::Array::removeAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 346 · function

```
void nv::Array::removeAt(uint index)
```

AST · строки 346–359

```
348 Вызывает nvCheck(index >= 0 && index < m_size)
350 Если ( m_size == 1 )
351   Вызывает clear()
353 Иначе
354   Вызывает m_buffer[index].~T()
356   Вызывает memmove( m_buffer+index, m_buffer+index+1, sizeof(T) * (m_size - 1 - index) )
357   Операция — m_size--
```

<a id="sym-2089368"></a>

## nv::Array::remove

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 362 · function

```
void nv::Array::remove(const T & element)
```

AST · строки 362–368

```
364 Цикл — for(PseudoIndex i = start(); !isDone(i); advance(i))
365   Вызывает removeAt(i)
366   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2089369"></a>

## nv::Array::insertAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 371 · function

```
void nv::Array::insertAt(uint index,const T & val=T ())
```

AST · строки 371–383

```
373 Вызывает nvCheck( index >= 0 && index <= m_size )
375 Вызывает resize( m_size + 1 )
377 Если ( index < m_size - 1 )
378   Вызывает memmove( m_buffer+index+1, m_buffer+index, sizeof(T) * (m_size - 1 - index) )
382 Операция — new(m_buffer+index) T(val)
```

<a id="sym-2089370"></a>

## nv::Array::append

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 386 · function

```
void nv::Array::append(const Array<T> & other)
```

Передаёт управление append с аргументами other.m_buffer, other.m_size. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает append(other.m_buffer, other.m_size)
```

<a id="sym-2089371"></a>

## nv::Array::append

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 392 · function

```
void nv::Array::append(const T other[],uint count)
```

AST · строки 392–402

```
394 Если ( count > 0 )
395   Объявляет — const uint old_size = m_size;
396   Вызывает resize(m_size + count)
398   Цикл — for( uint i = 0; i < count; i++ )
399     Записывает в m_buffer[old_size + i] значение other[i]
```

<a id="sym-2089372"></a>

## nv::Array::replaceWithLast

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 406 · function

```
void nv::Array::replaceWithLast(uint index)
```

AST · строки 406–412

```
408 Вызывает nvDebugCheck( index < m_size )
409 Записывает в m_buffer[index] значение back()
410 Вызывает (m_buffer+m_size-1)->~T()
411 Операция — m_size--
```

<a id="sym-2089373"></a>

## nv::Array::resize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 416 · function

```
void nv::Array::resize(uint new_size)
```

AST · строки 416–451

```
418 Объявляет — uint i;
419 Объявляет — uint old_size = m_size;
420 Записывает в m_size значение new_size
423 Цикл — for( i = new_size; i < old_size; i++ )
424   Вызывает (m_buffer+i)->~T()
427 Если ( m_size == 0 )
430 Иначе
430   Если ( m_size <= m_buffer_size/* && m_size > m_buffer_size >> 1*/)
432     Вызывает nvDebugCheck(m_buffer != NULL)
434   Иначе
435     Объявляет — uint new_buffer_size;
436     Если ( m_buffer_size == 0 )
438       Записывает в new_buffer_size значение m_size
440     Иначе
442       Записывает в new_buffer_size значение m_size + (m_size >> 2)
444     Вызывает allocate( new_buffer_size )
448 Цикл — for( i = old_size; i < new_size; i++ )
449   Операция — new(m_buffer+i) T
```

<a id="sym-2089374"></a>

## nv::Array::resize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 456 · function

```
void nv::Array::resize(uint new_size,const T & elem)
```

AST · строки 456–490

```
458 Объявляет — uint i;
459 Объявляет — uint old_size = m_size;
460 Записывает в m_size значение new_size
463 Цикл — for( i = new_size; i < old_size; i++ )
464   Вызывает (m_buffer+i)->~T()
467 Если ( m_size == 0 )
470 Иначе
470   Если ( m_size <= m_buffer_size && m_size > m_buffer_size >> 1 )
473   Иначе
474     Объявляет — uint new_buffer_size;
475     Если ( m_buffer_size == 0 )
477       Записывает в new_buffer_size значение m_size
479     Иначе
481       Записывает в new_buffer_size значение m_size + (m_size >> 2)
483     Вызывает allocate( new_buffer_size )
487 Цикл — for( i = old_size; i < new_size; i++ )
488   Операция — new(m_buffer+i) T( elem )
```

<a id="sym-2089375"></a>

## nv::Array::tighten

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 493 · function

```
void nv::Array::tighten()
```

AST · строки 493–496

```
494 Пустое тело функции.
```

<a id="sym-2089376"></a>

## nv::Array::clear

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 499 · function

```
void nv::Array::clear()
```

Передаёт управление resize с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает resize(0)
```

<a id="sym-2089377"></a>

## nv::Array::shrink

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 505 · function

```
void nv::Array::shrink()
```

AST · строки 505–510

```
507 Если ( m_size < m_buffer_size )
508   Вызывает allocate(m_size)
```

<a id="sym-2089378"></a>

## nv::Array::reserve

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 513 · function

```
void nv::Array::reserve(uint desired_size)
```

AST · строки 513–518

```
515 Если ( desired_size > m_buffer_size )
516   Вызывает allocate( desired_size )
```

<a id="sym-2089379"></a>

## nv::Array::copy

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 521 · function

```
void nv::Array::copy(const T * ptr,uint num)
```

AST · строки 521–527

```
523 Вызывает resize( num )
524 Цикл — for(uint i = 0; i < m_size; i++)
525   Записывает в m_buffer[i] значение ptr[i]
```

<a id="sym-2089380"></a>

## nv::Array::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 530 · function

```
void nv::Array::operator =(const Array<T> & a)
```

Передаёт управление copy с аргументами  a.m_buffer, a.m_size . Сам вызов записан как отдельная инструкция.

AST · строки 530–533

```
532 Вызывает copy( a.m_buffer, a.m_size )
```

<a id="sym-2089381"></a>

## nv::Array::start

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 559 · function

```
PseudoIndex nv::Array::start() const
```

AST · строки 559–559

```
559 Возвращает 0
```

<a id="sym-2089382"></a>

## nv::Array::isDone

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 560 · function

```
bool nv::Array::isDone(const PseudoIndex & i) const
```

AST · строки 560–560

```
560 Вызывает nvDebugCheck(i <= this->m_size)
560 Возвращает i == this->m_size
```

<a id="sym-2089383"></a>

## nv::Array::advance

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 561 · function

```
void nv::Array::advance(PseudoIndex & i) const
```

AST · строки 561–561

```
561 Вызывает nvDebugCheck(i <= this->m_size)
561 Операция — i++
```

<a id="sym-2089384"></a>

## nv::Array::operator []

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 564 · function

```
T & nv::Array::operator [](const PseudoIndexWrapper & i)
```

Границы Ctags · строки 564–566

```
565 Возвращает m_buffer[i(this)]
```

<a id="sym-2089385"></a>

## nv::Array::operator []

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 567 · function

```
const T & nv::Array::operator [](const PseudoIndexWrapper & i) const
```

Границы Ctags · строки 567–569

```
568 Возвращает m_buffer[i(this)]
```

<a id="sym-2089386"></a>

## nv::swap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 574 · function

```
void nv::swap(Array<T> & a,Array<T> & b)
```

AST · строки 574–579

```
576 Вызывает swap(a.m_buffer, b.m_buffer)
577 Вызывает swap(a.m_size, b.m_size)
578 Вызывает swap(a.m_buffer_size, b.m_buffer_size)
```

<a id="sym-2089387"></a>

## nv::Array::allocate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 585 · function

```
void nv::Array::allocate(uint rsize)
```

AST · строки 585–602

```
587 Записывает в m_buffer_size значение rsize
590 Если ( m_buffer_size == 0 )
591   Если ( m_buffer )
592     Вызывает mem::free( m_buffer )
593     Записывает в m_buffer значение NULL
598 Иначе
599   Если ( m_buffer )
599     Записывает в m_buffer значение (T *) mem::realloc( m_buffer, sizeof(T) * m_buffer_size )
600   Иначе
600     Записывает в m_buffer значение (T *) mem::malloc( sizeof(T) * m_buffer_size )
```

<a id="sym-2089388"></a>

## nv::HashMap::HashMap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 633 · function

```
nv::HashMap::HashMap()
```

AST · строки 633–633

```
633 Инициализирует — : entry_count(0), size_mask(-1), table(NULL)
633 Пустое тело функции.
```

<a id="sym-2089389"></a>

## nv::HashMap::HashMap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 636 · function

```
nv::HashMap::HashMap(int size_hint)
```

AST · строки 636–636

```
636 Инициализирует — : entry_count(0), size_mask(-1), table(NULL)
636 Вызывает setCapacity(size_hint)
```

<a id="sym-2089390"></a>

## nv::HashMap::~HashMap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 639 · function

```
nv::HashMap::~HashMap()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 639–639

```
639 Вызывает clear()
```

<a id="sym-2089391"></a>

## nv::HashMap::set

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 643 · function

```
void nv::HashMap::set(const T & key,const U & value)
```

AST · строки 643–654

```
645 Объявляет — int index = findIndex(key);
646 Если (index >= 0)
648   Записывает в E(index).value значение value
649   Завершает вызов без значения
653 Вызывает add(key, value)
```

<a id="sym-2089392"></a>

## nv::HashMap::add

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 658 · function

```
void nv::HashMap::add(const T & key,const U & value)
```

AST · строки 658–729

```
660 Вызывает nvCheck(findIndex(key) == -1)
662 Вызывает checkExpand()
663 Вызывает nvCheck(table != NULL)
664 Операция — entry_count++
666 Объявляет — const uint hash_value = hash_functor()(key);
667 Объявляет — const int index = hash_value & size_mask;
669 Объявляет — Entry * natural_entry = &(E(index));
671 Если (natural_entry->isEmpty())
674   Операция — new (natural_entry) Entry(key, value, -1, hash_value)
676 Иначе
679   Объявляет — int blank_index = index;
680   Цикл — for (;;)
682     Записывает в blank_index значение (blank_index + 1) & size_mask
683     Если (E(blank_index).isEmpty())
683       Выходит из ближайшего цикла или switch — break;
685   Объявляет — Entry * blank_entry = &E(blank_index);
687   Если (int(natural_entry->hash_value & size_mask) == index)
692     Операция — new (blank_entry) Entry(*natural_entry)
695     Записывает в natural_entry->key значение key
696     Записывает в natural_entry->value значение value
697     Записывает в natural_entry->next_in_chain значение blank_index
698     Записывает в natural_entry->hash_value значение hash_value
700   Иначе
707     Объявляет — int collided_index = natural_entry->hash_value & size_mask;
708     Цикл — for (;;)
710       Объявляет — Entry * e = &E(collided_index);
711       Если (e->next_in_chain == index)
714         Операция — new (blank_entry) Entry(*natural_entry)
715         Записывает в e->next_in_chain значение blank_index
716         Выходит из ближайшего цикла или switch — break;
718       Записывает в collided_index значение e->next_in_chain
719       Вызывает nvCheck(collided_index >= 0 && collided_index <= size_mask)
723     Записывает в natural_entry->key значение key
724     Записывает в natural_entry->value значение value
725     Записывает в natural_entry->hash_value значение hash_value
726     Записывает в natural_entry->next_in_chain значение -1
```

<a id="sym-2089393"></a>

## nv::HashMap::remove

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 733 · function

```
bool nv::HashMap::remove(const T & key)
```

AST · строки 733–764

```
735 Если (table == NULL)
737   Возвращает false
740 Объявляет — int index = findIndex(key);
741 Если (index < 0)
743   Возвращает false
746 Объявляет — Entry * entry = &E(index);
748 Если ( entry->isEndOfChain() )
749   Вызывает entry->clear()
751 Иначе
753   Объявляет — Entry & next_entry = E(entry->next_in_chain);
756   Операция — new (entry) Entry(next_entry)
758   Вызывает next_entry.clear()
761 Операция — entry_count--
763 Возвращает true
```

<a id="sym-2089394"></a>

## nv::HashMap::clear

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 768 · function

```
void nv::HashMap::clear()
```

AST · строки 768–786

```
770 Если (table != NULL)
773   Цикл — for (int i = 0, n = size_mask; i <= n; i++)
775     Объявляет — Entry * e = &E(i);
776     Если (e->isEmpty() == false)
778       Вызывает e->clear()
781   Вызывает mem::free(table)
782   Записывает в table значение NULL
783   Записывает в entry_count значение 0
784   Записывает в size_mask значение -1
```

<a id="sym-2089395"></a>

## nv::HashMap::isEmpty

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 790 · function

```
bool nv::HashMap::isEmpty() const
```

AST · строки 790–793

```
792 Возвращает table == NULL || entry_count == 0
```

<a id="sym-2089396"></a>

## nv::HashMap::get

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 807 · function

```
bool nv::HashMap::get(const T & key,U * value=NULL) const
```

AST · строки 807–818

```
809 Объявляет — int index = findIndex(key);
810 Если (index >= 0)
812   Если (value)
813     Записывает в *value значение E(index).value
815   Возвращает true
817 Возвращает false
```

<a id="sym-2089397"></a>

## nv::HashMap::contains

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 821 · function

```
bool nv::HashMap::contains(const T & key) const
```

Возвращает результат get с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–824

```
823 Возвращает get(key)
```

<a id="sym-2089398"></a>

## nv::HashMap::size

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 827 · function

```
int nv::HashMap::size() const
```

AST · строки 827–830

```
829 Возвращает entry_count
```

<a id="sym-2089399"></a>

## nv::HashMap::count

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 833 · function

```
int nv::HashMap::count() const
```

Возвращает результат size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–836

```
835 Возвращает size()
```

<a id="sym-2089400"></a>

## nv::HashMap::checkExpand

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 843 · function

```
void nv::HashMap::checkExpand()
```

AST · строки 843–853

```
845 Если (table == NULL)
847   Вызывает setRawCapacity(16)
849 Иначе
849   Если (entry_count * 3 > (size_mask + 1) * 2)
851     Вызывает setRawCapacity(entry_count * 2)
```

<a id="sym-2089401"></a>

## nv::HashMap::resize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 857 · function

```
void nv::HashMap::resize(int n)
```

Передаёт управление setCapacity с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 857–866

```
865 Вызывает setCapacity(n)
```

<a id="sym-2089402"></a>

## nv::HashMap::setCapacity

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 873 · function

```
void nv::HashMap::setCapacity(int new_size)
```

AST · строки 873–879

```
875 Объявляет — int new_raw_size = (new_size * 3) / 2;
876 Если (new_raw_size < size())
876   Завершает вызов без значения
878 Вызывает setRawCapacity(new_raw_size)
```

<a id="sym-2089403"></a>

## nv::HashMap::Entry::Entry

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 889 · function

```
nv::HashMap::Entry::Entry()
```

AST · строки 889–889

```
889 Инициализирует — : next_in_chain(-2)
889 Пустое тело функции.
```

<a id="sym-2089404"></a>

## nv::HashMap::Entry::Entry

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 890 · function

```
nv::HashMap::Entry::Entry(const Entry & e)
```

AST · строки 890–893

```
891 Инициализирует — : next_in_chain(e.next_in_chain), hash_value(e.hash_value), key(e.key), value(e.value)
892 Пустое тело функции.
```

<a id="sym-2089405"></a>

## nv::HashMap::Entry::Entry

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 894 · function

```
nv::HashMap::Entry::Entry(const T & k,const U & v,int next,int hash)
```

AST · строки 894–897

```
895 Инициализирует — : next_in_chain(next), hash_value(hash), key(k), value(v)
896 Пустое тело функции.
```

<a id="sym-2089406"></a>

## nv::HashMap::Entry::isEmpty

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 898 · function

```
bool nv::HashMap::Entry::isEmpty() const
```

Результат определяет оператор == для левого операнда next_in_chain и правого операнда -2.

AST · строки 898–898

```
898 Возвращает next_in_chain == -2
```

<a id="sym-2089407"></a>

## nv::HashMap::Entry::isEndOfChain

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 899 · function

```
bool nv::HashMap::Entry::isEndOfChain() const
```

Результат определяет оператор == для левого операнда next_in_chain и правого операнда -1.

AST · строки 899–899

```
899 Возвращает next_in_chain == -1
```

<a id="sym-2089408"></a>

## nv::HashMap::Entry::clear

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 901 · function

```
void nv::HashMap::Entry::clear()
```

AST · строки 901–906

```
903 Вызывает key.~T()
904 Вызывает value.~U()
905 Записывает в next_in_chain значение -2
```

<a id="sym-2089409"></a>

## nv::HashMap::start

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 912 · function

```
PseudoIndex nv::HashMap::start() const
```

AST · строки 912–912

```
912 Объявляет — PseudoIndex i = 0;
912 Вызывает findNext(i)
912 Возвращает i
```

<a id="sym-2089410"></a>

## nv::HashMap::isDone

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 913 · function

```
bool nv::HashMap::isDone(const PseudoIndex & i) const
```

AST · строки 913–913

```
913 Вызывает nvDebugCheck(i <= size_mask+1)
913 Возвращает i == size_mask+1
```

<a id="sym-2089411"></a>

## nv::HashMap::advance

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 914 · function

```
void nv::HashMap::advance(PseudoIndex & i) const
```

AST · строки 914–914

```
914 Вызывает nvDebugCheck(i <= size_mask+1)
914 Операция — i++
914 Вызывает findNext(i)
```

<a id="sym-2089412"></a>

## nv::HashMap::operator []

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 917 · function

```
Entry & nv::HashMap::operator [](const PseudoIndex & i)
```

Возвращает результат E с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 917–919

```
918 Возвращает E(i)
```

<a id="sym-2089413"></a>

## nv::HashMap::operator []

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 920 · function

```
const Entry & nv::HashMap::operator [](const PseudoIndex & i) const
```

Возвращает результат E с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 920–922

```
921 Возвращает E(i)
```

<a id="sym-2089414"></a>

## nv::HashMap::operator []

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 924 · function

```
Entry & nv::HashMap::operator [](const PseudoIndexWrapper & i)
```

Границы Ctags · строки 924–926

```
925 Возвращает E(i(this))
```

<a id="sym-2089415"></a>

## nv::HashMap::operator []

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 927 · function

```
const Entry & nv::HashMap::operator [](const PseudoIndexWrapper & i) const
```

Границы Ctags · строки 927–929

```
928 Возвращает E(i(this))
```

<a id="sym-2089416"></a>

## nv::HashMap::findIndex

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 937 · function

```
int nv::HashMap::findIndex(const T & key) const
```

AST · строки 937–969

```
939 Если (table == NULL)
939   Возвращает -1
941 Объявляет — uint hash_value = hash_functor()(key);
942 Объявляет — int index = hash_value & size_mask;
944 Объявляет — const Entry * e = &E(index);
945 Если (e->isEmpty())
945   Возвращает -1
946 Если (int(e->hash_value & size_mask) != index)
946   Возвращает -1
948 Цикл — for (;;)
950   Вызывает nvCheck((e->hash_value & size_mask) == (hash_value & size_mask))
952   Если (e->hash_value == hash_value && e->key == key)
955     Возвращает index
957   Вызывает nvDebugCheck(! (e->key == key))
960   Записывает в index значение e->next_in_chain
961   Если (index == -1)
961     Выходит из ближайшего цикла или switch — break;
963   Вызывает nvCheck(index >= 0 && index <= size_mask)
964   Записывает в e значение &E(index)
966   Вызывает nvCheck(e->isEmpty() == false)
968 Возвращает -1
```

<a id="sym-2089417"></a>

## nv::HashMap::E

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 972 · function

```
Entry & nv::HashMap::E(int index)
```

Границы Ctags · строки 972–977

```
974 Вызывает nvDebugCheck(table != NULL)
975 Вызывает nvDebugCheck(index >= 0 && index <= size_mask)
976 Возвращает table[index]
```

<a id="sym-2089418"></a>

## nv::HashMap::E

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 978 · function

```
const Entry & nv::HashMap::E(int index) const
```

Границы Ctags · строки 978–983

```
980 Вызывает nvDebugCheck(table != NULL)
981 Вызывает nvDebugCheck(index >= 0 && index <= size_mask)
982 Возвращает table[index]
```

<a id="sym-2089419"></a>

## nv::HashMap::setRawCapacity

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 992 · function

```
void nv::HashMap::setRawCapacity(int new_size)
```

AST · строки 992–1039

```
994 Если (new_size <= 0)
996   Вызывает clear()
997   Завершает вызов без значения
1001 Записывает в new_size значение nextPowerOfTwo(new_size)
1003 Объявляет — HashMap<T, U, hash_functor> new_hash;
1004 Записывает в new_hash.table значение (Entry *) mem::malloc(sizeof(Entry) * new_size)
1005 Вызывает nvDebugCheck(new_hash.table != NULL)
1007 Записывает в new_hash.entry_count значение 0
1008 Записывает в new_hash.size_mask значение new_size - 1
1009 Цикл — for (int i = 0; i < new_size; i++)
1011   Записывает в new_hash.E(i).next_in_chain значение -2
1015 Если (table != NULL)
1017   Цикл — for (int i = 0, n = size_mask; i <= n; i++)
1019     Объявляет — Entry * e = &E(i);
1020     Если (e->isEmpty() == false)
1023       Вызывает new_hash.add(e->key, e->value)
1024       Вызывает e->clear()
1029   Вызывает mem::free(table)
1033 Записывает в entry_count значение new_hash.entry_count
1034 Записывает в size_mask значение new_hash.size_mask
1035 Записывает в table значение new_hash.table
1036 Записывает в new_hash.entry_count значение 0
1037 Записывает в new_hash.size_mask значение -1
1038 Записывает в new_hash.table значение NULL
```

<a id="sym-2089420"></a>

## nv::HashMap::findNext

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Containers.h, строка 1042 · function

```
void nv::HashMap::findNext(PseudoIndex & i) const
```

AST · строки 1042–1046

```
1043 Цикл с условием — while (i <= size_mask && E(i).isEmpty())
1044   Операция — i++
```

<a id="sym-2089421"></a>

## nvAbort

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 96 · prototype

```
NVCORE_API int nvAbort(const char * exp,const char * file,int line,const char * func=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089422"></a>

## nvDebug

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 97 · prototype

```
NVCORE_API void NV_CDECL nvDebug(const char * msg,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089423"></a>

## nv::MessageHandler::log

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 103 · prototype

```
void nv::MessageHandler::log(const char * str,va_list arg)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089424"></a>

## nv::MessageHandler::~MessageHandler

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 104 · function

```
nv::MessageHandler::~MessageHandler()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-2089425"></a>

## nv::AssertHandler::assert

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 109 · prototype

```
int nv::AssertHandler::assert(const char * exp,const char * file,int line,const char * func=0)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089426"></a>

## nv::AssertHandler::~AssertHandler

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 110 · function

```
nv::AssertHandler::~AssertHandler()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-2089427"></a>

## nv::debug::dumpInfo

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 116 · prototype

```
NVCORE_API void nv::debug::dumpInfo()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-2091.md#sym-2090882)

<a id="sym-2089428"></a>

## nv::debug::setMessageHandler

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 119 · prototype

```
NVCORE_API void nv::debug::setMessageHandler(MessageHandler * messageHandler)
```

Комментарий исходника

```
These functions are not thread safe.
```

<a id="sym-2089429"></a>

## nv::debug::resetMessageHandler

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 120 · prototype

```
NVCORE_API void nv::debug::resetMessageHandler()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 39](symbols-2091.md#sym-2090878)

<a id="sym-2089430"></a>

## nv::debug::setAssertHandler

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 122 · prototype

```
NVCORE_API void nv::debug::setAssertHandler(AssertHandler * assertHanlder)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 53](symbols-2091.md#sym-2090880)

<a id="sym-2089431"></a>

## nv::debug::resetAssertHandler

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 123 · prototype

```
NVCORE_API void nv::debug::resetAssertHandler()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 56](symbols-2091.md#sym-2090881)

<a id="sym-2089432"></a>

## nv::debug::enableSigHandler

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 125 · prototype

```
NVCORE_API void nv::debug::enableSigHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089433"></a>

## nv::debug::disableSigHandler

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Debug.h, строка 126 · prototype

```
NVCORE_API void nv::debug::disableSigHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089434"></a>

## nvLoadLibrary

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Library.h, строка 16 · prototype

```
NVCORE_API void * nvLoadLibrary(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089435"></a>

## nvUnloadLibrary

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Library.h, строка 17 · prototype

```
NVCORE_API void nvUnloadLibrary(void * lib)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089436"></a>

## nvBindSymbol

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Library.h, строка 18 · prototype

```
NVCORE_API void * nvBindSymbol(void * lib,const char * symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089437"></a>

## Library::Library

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Library.h, строка 23 · function

```
Library::Library(const char * name)
```

AST · строки 23–26

```
25 Записывает в handle значение nvLoadLibrary(name)
```

<a id="sym-2089438"></a>

## Library::~Library

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Library.h, строка 27 · function

```
Library::~Library()
```

AST · строки 27–33

```
29 Если (isValid())
31   Вызывает nvUnloadLibrary(handle)
```

<a id="sym-2089439"></a>

## Library::isValid

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Library.h, строка 35 · function

```
bool Library::isValid() const
```

Результат определяет оператор != для левого операнда handle и правого операнда NULL.

AST · строки 35–38

```
37 Возвращает handle != NULL
```

<a id="sym-2089440"></a>

## Library::bindSymbol

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Library.h, строка 40 · function

```
void * Library::bindSymbol(const char * symbol)
```

Возвращает результат nvBindSymbol с аргументами handle, symbol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает nvBindSymbol(handle, symbol)
```

<a id="sym-2089441"></a>

## nv::mem::malloc

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 19 · prototype

```
NVCORE_API void * nv::mem::malloc(size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-2090.md#sym-2089445) · [строка 45](symbols-2090.md#sym-2089447) · [строка 55](symbols-2090.md#sym-2089449) · [строка 65](symbols-2090.md#sym-2089451)

<a id="sym-2089442"></a>

## nv::mem::malloc

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 20 · prototype

```
NVCORE_API void * nv::mem::malloc(size_t size,const char * file,int line)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-2090.md#sym-2089445) · [строка 45](symbols-2090.md#sym-2089447) · [строка 55](symbols-2090.md#sym-2089449) · [строка 65](symbols-2090.md#sym-2089451)

<a id="sym-2089443"></a>

## nv::mem::free

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 22 · prototype

```
NVCORE_API void nv::mem::free(const void * ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 40](symbols-2090.md#sym-2089446) · [строка 50](symbols-2090.md#sym-2089448) · [строка 60](symbols-2090.md#sym-2089450) · [строка 70](symbols-2090.md#sym-2089452)

<a id="sym-2089444"></a>

## nv::mem::realloc

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 23 · prototype

```
NVCORE_API void * nv::mem::realloc(void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089445"></a>

## operator new

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 33 · function

```
void * operator new(std::size_t size)
```

Возвращает результат nv::mem::malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает nv::mem::malloc(size)
```

<a id="sym-2089446"></a>

## operator delete

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 38 · function

```
void operator delete(void * p)
```

Передаёт управление nv::mem::free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает nv::mem::free(p)
```

<a id="sym-2089447"></a>

## operator new[] 

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 43 · function

```
void * operator new[] (std::size_t size)
```

Возвращает результат nv::mem::malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает nv::mem::malloc(size)
```

<a id="sym-2089448"></a>

## operator delete[] 

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 48 · function

```
void operator delete[] (void * p)
```

Передаёт управление nv::mem::free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает nv::mem::free(p)
```

<a id="sym-2089449"></a>

## operator new

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 53 · function

```
void * operator new(size_t size)
```

Возвращает результат nv::mem::malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает nv::mem::malloc(size)
```

<a id="sym-2089450"></a>

## operator delete

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 58 · function

```
void operator delete(void * p)
```

Передаёт управление nv::mem::free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает nv::mem::free(p)
```

<a id="sym-2089451"></a>

## operator new[] 

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 63 · function

```
void * operator new[] (size_t size)
```

Возвращает результат nv::mem::malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает nv::mem::malloc(size)
```

<a id="sym-2089452"></a>

## operator delete[] 

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Memory.h, строка 68 · function

```
void operator delete[] (void * p)
```

Передаёт управление nv::mem::free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает nv::mem::free(p)
```

<a id="sym-2089453"></a>

## nvPrefetch

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Prefetch.h, строка 16 · function

```
void nvPrefetch(const void * mem)
```

AST с фрагментами · строки 16–21

```
18 Фрагмент с неоднозначным синтаксисом — __asm
18 Объявляет — mov ecx, mem __asm prefetcht0 [ecx];
```

<a id="sym-2089454"></a>

## nv::AutoPtr::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 28 · prototype

```
nv::AutoPtr::NV_FORBID_COPY(AutoPtr)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089455"></a>

## nv::AutoPtr::NV_FORBID_HEAPALLOC

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 29 · prototype

```
nv::AutoPtr::NV_FORBID_HEAPALLOC()
```

[Одноимённые определения макроса](macros.md#macro-1602)

<a id="sym-2089456"></a>

## nv::AutoPtr::AutoPtr

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 33 · function

```
nv::AutoPtr::AutoPtr()
```

AST · строки 33–33

```
33 Инициализирует — : m_ptr(NULL)
33 Пустое тело функции.
```

<a id="sym-2089457"></a>

## nv::AutoPtr::AutoPtr

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 36 · function

```
nv::AutoPtr::AutoPtr(T * p)
```

AST · строки 36–36

```
36 Инициализирует — : m_ptr(p)
36 Пустое тело функции.
```

<a id="sym-2089458"></a>

## nv::AutoPtr::~AutoPtr

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 39 · function

```
nv::AutoPtr::~AutoPtr()
```

AST · строки 39–42

```
40 Операция — delete m_ptr
41 Записывает в m_ptr значение NULL
```

<a id="sym-2089459"></a>

## nv::AutoPtr::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 45 · function

```
void nv::AutoPtr::operator =(T * p)
```

AST · строки 45–51

```
46 Если (p != m_ptr)
48   Операция — delete m_ptr
49   Записывает в m_ptr значение p
```

<a id="sym-2089460"></a>

## nv::AutoPtr::operator ->

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 54 · function

```
T * nv::AutoPtr::operator ->() const
```

AST · строки 54–57

```
55 Вызывает nvDebugCheck(m_ptr != NULL)
56 Возвращает m_ptr
```

<a id="sym-2089461"></a>

## nv::AutoPtr::operator *

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 60 · function

```
T & nv::AutoPtr::operator *() const
```

Границы Ctags · строки 60–63

```
61 Вызывает nvDebugCheck(m_ptr != NULL)
62 Возвращает *m_ptr
```

<a id="sym-2089462"></a>

## nv::AutoPtr::ptr

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 66 · function

```
T * nv::AutoPtr::ptr() const
```

AST · строки 66–66

```
66 Возвращает m_ptr
```

<a id="sym-2089463"></a>

## nv::AutoPtr::release

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 69 · function

```
T * nv::AutoPtr::release()
```

AST · строки 69–73

```
70 Объявляет — T * tmp = m_ptr;
71 Записывает в m_ptr значение NULL
72 Возвращает tmp
```

<a id="sym-2089464"></a>

## nv::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 76 · function

```
bool nv::operator ==(const AutoPtr<T> & ap,const T * const p)
```

AST · строки 76–78

```
77 Возвращает (ap.ptr() == p)
```

<a id="sym-2089465"></a>

## nv::operator !=

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 81 · function

```
bool nv::operator !=(const AutoPtr<T> & ap,const T * const p)
```

AST · строки 81–83

```
82 Возвращает (ap.ptr() != p)
```

<a id="sym-2089466"></a>

## nv::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 86 · function

```
bool nv::operator ==(const T * const p,const AutoPtr<T> & ap)
```

AST · строки 86–88

```
87 Возвращает (ap.ptr() == p)
```

<a id="sym-2089467"></a>

## nv::operator !=

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 91 · function

```
bool nv::operator !=(const T * const p,const AutoPtr<T> & ap)
```

AST · строки 91–93

```
92 Возвращает (ap.ptr() != p)
```

<a id="sym-2089468"></a>

## nv::Pointer::Pointer

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 211 · function

```
nv::Pointer::Pointer()
```

AST · строки 211–213

```
211 Инициализирует — : m_ptr(NULL)
212 Пустое тело функции.
```

<a id="sym-2089469"></a>

## nv::Pointer::Pointer

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 217 · function

```
nv::Pointer::Pointer(const Pointer<OtherBase> & tc)
```

AST · строки 217–223

```
219 Записывает в m_ptr значение static_cast<BaseClass *>( tc.ptr() )
220 Если ( m_ptr )
221   Вызывает m_ptr->addRef()
```

<a id="sym-2089470"></a>

## nv::Pointer::Pointer

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 226 · function

```
nv::Pointer::Pointer(const ThisType & bc)
```

AST · строки 226–232

```
228 Записывает в m_ptr значение bc.ptr()
229 Если ( m_ptr )
230   Вызывает m_ptr->addRef()
```

<a id="sym-2089471"></a>

## nv::Pointer::Pointer

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 235 · function

```
nv::Pointer::Pointer(BaseClass * bc)
```

AST · строки 235–241

```
237 Записывает в m_ptr значение bc
238 Если ( m_ptr )
239   Вызывает m_ptr->addRef()
```

<a id="sym-2089472"></a>

## nv::Pointer::~Pointer

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 244 · function

```
nv::Pointer::~Pointer()
```

Передаёт управление set с аргументами NULL. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает set(NULL)
```

<a id="sym-2089473"></a>

## nv::Pointer::operator ->

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 253 · function

```
BaseClass * nv::Pointer::operator ->() const
```

AST · строки 253–257

```
255 Вызывает nvCheck( m_ptr != NULL )
256 Возвращает m_ptr
```

<a id="sym-2089474"></a>

## nv::Pointer::operator *

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 260 · function

```
BaseClass & nv::Pointer::operator *() const
```

Границы Ctags · строки 260–264

```
262 Вызывает nvCheck( m_ptr != NULL )
263 Возвращает *m_ptr
```

<a id="sym-2089475"></a>

## nv::Pointer::ptr

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 267 · function

```
BaseClass * nv::Pointer::ptr() const
```

AST · строки 267–270

```
269 Возвращает m_ptr
```

<a id="sym-2089476"></a>

## nv::Pointer::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 278 · function

```
void nv::Pointer::operator =(const Pointer<OtherBase> & tc)
```

AST · строки 278–281

```
280 Вызывает set( static_cast<BaseClass *>(tc.ptr()) )
```

<a id="sym-2089477"></a>

## nv::Pointer::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 284 · function

```
void nv::Pointer::operator =(const ThisType & bc)
```

AST · строки 284–287

```
286 Вызывает set( bc.ptr() )
```

<a id="sym-2089478"></a>

## nv::Pointer::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 290 · function

```
void nv::Pointer::operator =(BaseClass * bc)
```

Передаёт управление set с аргументами  bc . Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает set( bc )
```

<a id="sym-2089479"></a>

## nv::Pointer::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 301 · function

```
bool nv::Pointer::operator ==(const Pointer<OtherBase> & other) const
```

AST · строки 301–304

```
303 Возвращает m_ptr == other.ptr()
```

<a id="sym-2089480"></a>

## nv::Pointer::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 307 · function

```
bool nv::Pointer::operator ==(const ThisType & bc) const
```

AST · строки 307–310

```
309 Возвращает m_ptr == bc.ptr()
```

<a id="sym-2089481"></a>

## nv::Pointer::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 313 · function

```
bool nv::Pointer::operator ==(const BaseClass * const bc) const
```

Результат определяет оператор == для левого операнда m_ptr и правого операнда bc.

AST · строки 313–316

```
315 Возвращает m_ptr == bc
```

<a id="sym-2089482"></a>

## nv::Pointer::operator !=

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 320 · function

```
bool nv::Pointer::operator !=(const Pointer<OtherBase> & other) const
```

AST · строки 320–323

```
322 Возвращает m_ptr != other.ptr()
```

<a id="sym-2089483"></a>

## nv::Pointer::operator !=

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 326 · function

```
bool nv::Pointer::operator !=(const ThisType & bc) const
```

AST · строки 326–329

```
328 Возвращает m_ptr != bc.ptr()
```

<a id="sym-2089484"></a>

## nv::Pointer::operator !=

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 332 · function

```
bool nv::Pointer::operator !=(const BaseClass * const bc) const
```

Результат определяет оператор != для левого операнда m_ptr и правого операнда bc.

AST · строки 332–335

```
334 Возвращает m_ptr != bc
```

<a id="sym-2089485"></a>

## nv::Pointer::operator <

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 338 · function

```
bool nv::Pointer::operator <(const ThisType & p) const
```

AST · строки 338–341

```
340 Возвращает m_ptr < p.ptr()
```

<a id="sym-2089486"></a>

## nv::Pointer::set

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Ptr.h, строка 347 · function

```
void nv::Pointer::set(BaseClass * p)
```

AST · строки 347–354

```
349 Если ( m_ptr != p )
350   Если ( m_ptr )
350     Вызывает m_ptr->release()
351   Если ( p )
351     Вызывает p->addRef()
352   Записывает в m_ptr значение p
```

<a id="sym-2089487"></a>

## RadixSort::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 22 · prototype

```
RadixSort::NV_FORBID_COPY(RadixSort)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089488"></a>

## RadixSort::RadixSort

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 25 · prototype

```
RadixSort::RadixSort()
```

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-2089489"></a>

## RadixSort::~RadixSort

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 26 · prototype

```
RadixSort::~RadixSort()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089490"></a>

## RadixSort::sort

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 29 · prototype

```
RadixSort & RadixSort::sort(const uint32 * input,uint32 nb,bool signedvalues=true)
```

Комментарий исходника

```
Sorting methods
```

<a id="sym-2089491"></a>

## RadixSort::sort

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 30 · prototype

```
RadixSort & RadixSort::sort(const float * input,uint32 nb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089492"></a>

## RadixSort::indices

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 33 · function

```
uint32 * RadixSort::indices() const
```

AST · строки 33–33

```
33 Возвращает mIndices
```

<a id="sym-2089493"></a>

## RadixSort::recyclable

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 36 · function

```
uint32 * RadixSort::recyclable() const
```

AST · строки 36–36

```
36 Возвращает mIndices2
```

<a id="sym-2089494"></a>

## RadixSort::usedRam

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 39 · prototype

```
uint32 RadixSort::usedRam() const
```

Комментарий исходника

```
Stats
```

<a id="sym-2089495"></a>

## RadixSort::totalCalls

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 42 · function

```
uint32 RadixSort::totalCalls() const
```

AST · строки 42–42

```
42 Возвращает mTotalCalls
```

<a id="sym-2089496"></a>

## RadixSort::hits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 45 · function

```
uint32 RadixSort::hits() const
```

AST · строки 45–45

```
45 Возвращает mNbHits
```

<a id="sym-2089497"></a>

## RadixSort::resize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 63 · prototype

```
bool RadixSort::resize(uint32 nb)
```

Комментарий исходника

```
Internal methods
```

<a id="sym-2089498"></a>

## RadixSort::resetIndices

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Radix.h, строка 64 · prototype

```
void RadixSort::resetIndices()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089499"></a>

## nv::fileOpen

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 14 · function

```
FILE * nv::fileOpen(const char * fileName,const char * mode)
```

AST · строки 14–26

```
16 Вызывает nvCheck(fileName != NULL)
17 Ветка препроцессора — #if NV_CC_MSVC && _MSC_VER >= 1400
18   Объявляет — FILE * fp;
19   Если (fopen_s(&fp, fileName, mode) == 0)
20     Возвращает fp
22   Возвращает NULL
23   Ветка препроцессора — #else
24     Возвращает fopen(fileName, mode)
```

<a id="sym-2089500"></a>

## nv::StdStream::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 32 · prototype

```
nv::StdStream::NV_FORBID_COPY(StdStream)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089501"></a>

## nv::StdStream::StdStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 36 · function

```
nv::StdStream::StdStream(FILE * fp,bool autoclose=true)
```

AST · строки 36–37

```
36 Инициализирует — : m_fp(fp), m_autoclose(autoclose)
37 Пустое тело функции.
```

<a id="sym-2089502"></a>

## nv::StdStream::~StdStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 40 · function

```
nv::StdStream::~StdStream()
```

AST · строки 40–45

```
42 Если ( m_fp != NULL && m_autoclose )
43   Вызывает fclose( m_fp )
```

<a id="sym-2089503"></a>

## nv::StdStream::seek

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 50 · function

```
void nv::StdStream::seek(uint pos)
```

AST · строки 50–55

```
52 Вызывает nvDebugCheck(m_fp != NULL)
53 Вызывает nvDebugCheck(pos < size())
54 Вызывает fseek(m_fp, pos, SEEK_SET)
```

<a id="sym-2089504"></a>

## nv::StdStream::tell

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 57 · function

```
uint nv::StdStream::tell() const
```

AST · строки 57–61

```
59 Вызывает nvDebugCheck(m_fp != NULL)
60 Возвращает ftell(m_fp)
```

<a id="sym-2089505"></a>

## nv::StdStream::size

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 63 · function

```
uint nv::StdStream::size() const
```

AST · строки 63–71

```
65 Вызывает nvDebugCheck(m_fp != NULL)
66 Объявляет — uint pos = ftell(m_fp);
67 Вызывает fseek(m_fp, 0, SEEK_END)
68 Объявляет — uint end = ftell(m_fp);
69 Вызывает fseek(m_fp, pos, SEEK_SET)
70 Возвращает end
```

<a id="sym-2089506"></a>

## nv::StdStream::isError

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 73 · function

```
bool nv::StdStream::isError() const
```

AST · строки 73–76

```
75 Возвращает m_fp == NULL || ferror( m_fp ) != 0
```

<a id="sym-2089507"></a>

## nv::StdStream::clearError

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 78 · function

```
void nv::StdStream::clearError()
```

AST · строки 78–82

```
80 Вызывает nvDebugCheck(m_fp != NULL)
81 Вызывает clearerr(m_fp)
```

<a id="sym-2089508"></a>

## nv::StdStream::isAtEnd

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 84 · function

```
bool nv::StdStream::isAtEnd() const
```

AST · строки 84–88

```
86 Вызывает nvDebugCheck(m_fp != NULL)
87 Возвращает feof( m_fp ) != 0
```

<a id="sym-2089509"></a>

## nv::StdStream::isSeekable

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 91 · function

```
bool nv::StdStream::isSeekable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-2089510"></a>

## nv::StdOutputStream::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 105 · prototype

```
nv::StdOutputStream::NV_FORBID_COPY(StdOutputStream)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089511"></a>

## nv::StdOutputStream::StdOutputStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 109 · function

```
nv::StdOutputStream::StdOutputStream(const char * name)
```

AST · строки 109–110

```
109 Инициализирует — : StdStream(fileOpen(name, "wb"))
110 Пустое тело функции.
```

<a id="sym-2089512"></a>

## nv::StdOutputStream::StdOutputStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 113 · function

```
nv::StdOutputStream::StdOutputStream(FILE * fp,bool autoclose=true)
```

AST · строки 113–115

```
113 Инициализирует — : StdStream(fp, autoclose)
114 Пустое тело функции.
```

<a id="sym-2089513"></a>

## nv::StdOutputStream::serialize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 120 · function

```
uint nv::StdOutputStream::serialize(void * data,uint len)
```

AST · строки 120–125

```
122 Вызывает nvDebugCheck(data != NULL)
123 Вызывает nvDebugCheck(m_fp != NULL)
124 Возвращает (uint)fwrite(data, 1, len, m_fp)
```

<a id="sym-2089514"></a>

## nv::StdOutputStream::isLoading

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 127 · function

```
bool nv::StdOutputStream::isLoading() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–130

```
129 Возвращает false
```

<a id="sym-2089515"></a>

## nv::StdOutputStream::isSaving

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 132 · function

```
bool nv::StdOutputStream::isSaving() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–135

```
134 Возвращает true
```

<a id="sym-2089516"></a>

## nv::StdInputStream::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 144 · prototype

```
nv::StdInputStream::NV_FORBID_COPY(StdInputStream)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089517"></a>

## nv::StdInputStream::StdInputStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 148 · function

```
nv::StdInputStream::StdInputStream(const char * name)
```

AST · строки 148–149

```
148 Инициализирует — : StdStream(fileOpen(name, "rb"))
149 Пустое тело функции.
```

<a id="sym-2089518"></a>

## nv::StdInputStream::StdInputStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 152 · function

```
nv::StdInputStream::StdInputStream(FILE * fp,bool autoclose=true)
```

AST · строки 152–154

```
152 Инициализирует — : StdStream(fp, autoclose)
153 Пустое тело функции.
```

<a id="sym-2089519"></a>

## nv::StdInputStream::serialize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 159 · function

```
uint nv::StdInputStream::serialize(void * data,uint len)
```

AST · строки 159–164

```
161 Вызывает nvDebugCheck(data != NULL)
162 Вызывает nvDebugCheck(m_fp != NULL)
163 Возвращает (uint)fread(data, 1, len, m_fp)
```

<a id="sym-2089520"></a>

## nv::StdInputStream::isLoading

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 166 · function

```
bool nv::StdInputStream::isLoading() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–169

```
168 Возвращает true
```

<a id="sym-2089521"></a>

## nv::StdInputStream::isSaving

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 171 · function

```
bool nv::StdInputStream::isSaving() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–174

```
173 Возвращает false
```

<a id="sym-2089522"></a>

## nv::MemoryInputStream::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 183 · prototype

```
nv::MemoryInputStream::NV_FORBID_COPY(MemoryInputStream)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089523"></a>

## nv::MemoryInputStream::MemoryInputStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 187 · function

```
nv::MemoryInputStream::MemoryInputStream(const uint8 * mem,uint size)
```

AST · строки 187–188

```
187 Инициализирует — : m_mem(mem), m_ptr(mem), m_size(size)
188 Пустое тело функции.
```

<a id="sym-2089524"></a>

## nv::MemoryInputStream::serialize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 193 · function

```
uint nv::MemoryInputStream::serialize(void * data,uint len)
```

AST · строки 193–205

```
195 Вызывает nvDebugCheck(data != NULL)
196 Вызывает nvDebugCheck(!isError())
198 Объявляет — uint left = m_size - tell();
199 Если (len > left)
199   Записывает в len значение left
201 Вызывает memcpy( data, m_ptr, len )
202 Обновляет m_ptr операцией += с len
204 Возвращает len
```

<a id="sym-2089525"></a>

## nv::MemoryInputStream::seek

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 207 · function

```
void nv::MemoryInputStream::seek(uint pos)
```

AST · строки 207–212

```
209 Вызывает nvDebugCheck(!isError())
210 Записывает в m_ptr значение m_mem + pos
211 Вызывает nvDebugCheck(!isError())
```

<a id="sym-2089526"></a>

## nv::MemoryInputStream::tell

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 214 · function

```
uint nv::MemoryInputStream::tell() const
```

AST · строки 214–218

```
216 Вызывает nvDebugCheck(m_ptr >= m_mem)
217 Возвращает uint(m_ptr - m_mem)
```

<a id="sym-2089527"></a>

## nv::MemoryInputStream::size

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 220 · function

```
uint nv::MemoryInputStream::size() const
```

AST · строки 220–223

```
222 Возвращает m_size
```

<a id="sym-2089528"></a>

## nv::MemoryInputStream::isError

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 225 · function

```
bool nv::MemoryInputStream::isError() const
```

AST · строки 225–228

```
227 Возвращает m_mem == NULL || m_ptr > m_mem + m_size || m_ptr < m_mem
```

<a id="sym-2089529"></a>

## nv::MemoryInputStream::clearError

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 230 · function

```
void nv::MemoryInputStream::clearError()
```

AST · строки 230–233

```
231 Пустое тело функции.
```

<a id="sym-2089530"></a>

## nv::MemoryInputStream::isAtEnd

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 235 · function

```
bool nv::MemoryInputStream::isAtEnd() const
```

AST · строки 235–238

```
237 Возвращает m_ptr == m_mem + m_size
```

<a id="sym-2089531"></a>

## nv::MemoryInputStream::isSeekable

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 241 · function

```
bool nv::MemoryInputStream::isSeekable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 241–244

```
243 Возвращает true
```

<a id="sym-2089532"></a>

## nv::MemoryInputStream::isLoading

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 246 · function

```
bool nv::MemoryInputStream::isLoading() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 246–249

```
248 Возвращает true
```

<a id="sym-2089533"></a>

## nv::MemoryInputStream::isSaving

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 251 · function

```
bool nv::MemoryInputStream::isSaving() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–254

```
253 Возвращает false
```

<a id="sym-2089534"></a>

## nv::ProtectedStream::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 270 · prototype

```
nv::ProtectedStream::NV_FORBID_COPY(ProtectedStream)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089535"></a>

## nv::ProtectedStream::ProtectedStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 274 · function

```
nv::ProtectedStream::ProtectedStream(Stream & s)
```

AST · строки 274–276

```
274 Инициализирует — : m_s(&s), m_autodelete(false)
275 Пустое тело функции.
```

<a id="sym-2089536"></a>

## nv::ProtectedStream::ProtectedStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 279 · function

```
nv::ProtectedStream::ProtectedStream(Stream * s,bool autodelete=true)
```

AST · строки 279–283

```
279 Инициализирует — : m_s(s), m_autodelete(autodelete)
282 Вызывает nvDebugCheck(m_s != NULL)
```

<a id="sym-2089537"></a>

## nv::ProtectedStream::~ProtectedStream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 286 · function

```
nv::ProtectedStream::~ProtectedStream()
```

AST · строки 286–291

```
288 Если ( m_autodelete )
289   Операция — delete m_s
```

<a id="sym-2089538"></a>

## nv::ProtectedStream::serialize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 296 · function

```
uint nv::ProtectedStream::serialize(void * data,uint len)
```

AST · строки 296–306

```
298 Вызывает nvDebugCheck(data != NULL)
299 Записывает в len значение m_s->serialize( data, len )
301 Если ( m_s->isError() )
302   Выбрасывает исключение — throw std::exception();
305 Возвращает len
```

<a id="sym-2089539"></a>

## nv::ProtectedStream::seek

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 308 · function

```
void nv::ProtectedStream::seek(uint pos)
```

AST · строки 308–315

```
310 Вызывает m_s->seek( pos )
312 Если ( m_s->isError() )
313   Выбрасывает исключение — throw std::exception();
```

<a id="sym-2089540"></a>

## nv::ProtectedStream::tell

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 317 · function

```
uint nv::ProtectedStream::tell() const
```

Возвращает результат m_s->tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает m_s->tell()
```

<a id="sym-2089541"></a>

## nv::ProtectedStream::size

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 322 · function

```
uint nv::ProtectedStream::size() const
```

Возвращает результат m_s->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает m_s->size()
```

<a id="sym-2089542"></a>

## nv::ProtectedStream::isError

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 327 · function

```
bool nv::ProtectedStream::isError() const
```

Возвращает результат m_s->isError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает m_s->isError()
```

<a id="sym-2089543"></a>

## nv::ProtectedStream::clearError

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 332 · function

```
void nv::ProtectedStream::clearError()
```

Передаёт управление m_s->clearError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает m_s->clearError()
```

<a id="sym-2089544"></a>

## nv::ProtectedStream::isAtEnd

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 337 · function

```
bool nv::ProtectedStream::isAtEnd() const
```

Возвращает результат m_s->isAtEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает m_s->isAtEnd()
```

<a id="sym-2089545"></a>

## nv::ProtectedStream::isSeekable

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 342 · function

```
bool nv::ProtectedStream::isSeekable() const
```

Возвращает результат m_s->isSeekable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает m_s->isSeekable()
```

<a id="sym-2089546"></a>

## nv::ProtectedStream::isLoading

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 347 · function

```
bool nv::ProtectedStream::isLoading() const
```

Возвращает результат m_s->isLoading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает m_s->isLoading()
```

<a id="sym-2089547"></a>

## nv::ProtectedStream::isSaving

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StdStream.h, строка 352 · function

```
bool nv::ProtectedStream::isSaving() const
```

Возвращает результат m_s->isSaving без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает m_s->isSaving()
```

<a id="sym-2089548"></a>

## nv::strHash

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 15 · prototype

```
uint nv::strHash(const char * str,uint h)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089549)

<a id="sym-2089549"></a>

## nv::strHash

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 18 · function

```
uint nv::strHash(const char * data,uint h=5381)
```

AST · строки 18–26

```
20 Объявляет — uint i = 0;
21 Цикл с условием — while(data[i] != 0)
22   Записывает в h значение (33 * h) ^ uint(data[i])
23   Операция — i++
25 Возвращает h
```

<a id="sym-2089550"></a>

## nv::hash::operator ()

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 29 · function

```
uint nv::hash::operator ()(const char * str) const
```

Возвращает результат strHash с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает strHash(str)
```

<a id="sym-2089551"></a>

## nv::strCaseCmp

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 32 · prototype

```
NVCORE_API int nv::strCaseCmp(const char * s1,const char * s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089552"></a>

## nv::strCmp

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 33 · prototype

```
NVCORE_API int nv::strCmp(const char * s1,const char * s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089553"></a>

## nv::strCpy

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 34 · prototype

```
NVCORE_API void nv::strCpy(char * dst,int size,const char * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089554"></a>

## nv::strCpy

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 35 · prototype

```
NVCORE_API void nv::strCpy(char * dst,int size,const char * src,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089555"></a>

## nv::strCat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 36 · prototype

```
NVCORE_API void nv::strCat(char * dst,int size,const char * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089556"></a>

## nv::strMatch

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 38 · prototype

```
NVCORE_API bool nv::strMatch(const char * str,const char * pat)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089557"></a>

## nv::StringBuilder::StringBuilder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 46 · prototype

```
nv::StringBuilder::StringBuilder()
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается StringBuilder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089558"></a>

## nv::StringBuilder::StringBuilder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 47 · prototype

```
nv::StringBuilder::StringBuilder(int size_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089559"></a>

## nv::StringBuilder::StringBuilder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 48 · prototype

```
nv::StringBuilder::StringBuilder(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089560"></a>

## nv::StringBuilder::StringBuilder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 49 · prototype

```
nv::StringBuilder::StringBuilder(const StringBuilder &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089561"></a>

## nv::StringBuilder::~StringBuilder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 51 · prototype

```
nv::StringBuilder::~StringBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089562"></a>

## nv::StringBuilder::format

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 53 · prototype

```
StringBuilder & nv::StringBuilder::format(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089563"></a>

## nv::StringBuilder::format

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 54 · prototype

```
StringBuilder & nv::StringBuilder::format(const char * format,va_list arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089564"></a>

## nv::StringBuilder::append

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 56 · prototype

```
StringBuilder & nv::StringBuilder::append(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089565"></a>

## nv::StringBuilder::appendFormat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 57 · prototype

```
StringBuilder & nv::StringBuilder::appendFormat(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089566"></a>

## nv::StringBuilder::appendFormat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 58 · prototype

```
StringBuilder & nv::StringBuilder::appendFormat(const char * format,va_list arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089567"></a>

## nv::StringBuilder::number

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 60 · prototype

```
StringBuilder & nv::StringBuilder::number(int i,int base=10)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089568"></a>

## nv::StringBuilder::number

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 61 · prototype

```
StringBuilder & nv::StringBuilder::number(uint i,int base=10)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089569"></a>

## nv::StringBuilder::reserve

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 63 · prototype

```
StringBuilder & nv::StringBuilder::reserve(uint size_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089570"></a>

## nv::StringBuilder::copy

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 64 · prototype

```
StringBuilder & nv::StringBuilder::copy(const char * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-2090.md#sym-2089580) · [строка 86](symbols-2090.md#sym-2089581)

<a id="sym-2089571"></a>

## nv::StringBuilder::copy

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 65 · prototype

```
StringBuilder & nv::StringBuilder::copy(const StringBuilder & str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-2090.md#sym-2089580) · [строка 86](symbols-2090.md#sym-2089581)

<a id="sym-2089572"></a>

## nv::StringBuilder::toLower

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 67 · prototype

```
StringBuilder & nv::StringBuilder::toLower()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089573"></a>

## nv::StringBuilder::toUpper

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 68 · prototype

```
StringBuilder & nv::StringBuilder::toUpper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089574"></a>

## nv::StringBuilder::reset

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 70 · prototype

```
void nv::StringBuilder::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089575"></a>

## nv::StringBuilder::isNull

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 71 · function

```
bool nv::StringBuilder::isNull() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 71–71

```
71 Возвращает m_size == 0
```

<a id="sym-2089576"></a>

## nv::StringBuilder::operator const char*

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 74 · function

```
nv::StringBuilder::operator const char*() const
```

Границы Ctags · строки 74–74

```
74 Возвращает m_str
```

<a id="sym-2089577"></a>

## nv::StringBuilder::operator char*

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 75 · function

```
nv::StringBuilder::operator char*()
```

Границы Ctags · строки 75–75

```
75 Возвращает m_str
```

<a id="sym-2089578"></a>

## nv::StringBuilder::str

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 76 · function

```
const char * nv::StringBuilder::str() const
```

AST · строки 76–76

```
76 Возвращает m_str
```

<a id="sym-2089579"></a>

## nv::StringBuilder::str

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 77 · function

```
char * nv::StringBuilder::str()
```

AST · строки 77–77

```
77 Возвращает m_str
```

<a id="sym-2089580"></a>

## nv::StringBuilder::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 80 · function

```
StringBuilder & nv::StringBuilder::operator =(const StringBuilder & s)
```

Возвращает результат copy с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–82

```
81 Возвращает copy(s)
```

<a id="sym-2089581"></a>

## nv::StringBuilder::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 85 · function

```
StringBuilder & nv::StringBuilder::operator =(const char * s)
```

Возвращает результат copy с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–87

```
86 Возвращает copy(s)
```

<a id="sym-2089582"></a>

## nv::StringBuilder::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 90 · function

```
bool nv::StringBuilder::operator ==(const StringBuilder & s) const
```

AST · строки 90–94

```
91 Если (s.isNull())
91   Возвращает isNull()
92 Иначе
92   Если (isNull())
92     Возвращает false
93   Иначе
93     Возвращает strcmp(s.m_str, m_str) != 0
```

<a id="sym-2089583"></a>

## nv::StringBuilder::length

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 97 · function

```
uint nv::StringBuilder::length() const
```

AST · строки 97–97

```
97 Возвращает isNull() ? 0 : uint(strlen(m_str))
```

<a id="sym-2089584"></a>

## nv::StringBuilder::capacity

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 100 · function

```
uint nv::StringBuilder::capacity() const
```

AST · строки 100–100

```
100 Возвращает m_size
```

<a id="sym-2089585"></a>

## nv::StringBuilder::hash

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 103 · function

```
uint nv::StringBuilder::hash() const
```

AST · строки 103–103

```
103 Возвращает isNull() ? 0 : strHash(m_str)
```

<a id="sym-2089586"></a>

## nv::swap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 106 · function

```
void nv::swap(StringBuilder & a,StringBuilder & b)
```

AST · строки 106–109

```
107 Вызывает nv::swap(a.m_size, b.m_size)
108 Вызывает nv::swap(a.m_str, b.m_str)
```

<a id="sym-2089587"></a>

## nv::Path::Path

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 126 · function

```
nv::Path::Path()
```

AST · строки 126–126

```
126 Инициализирует — : StringBuilder()
126 Пустое тело функции.
```

<a id="sym-2089588"></a>

## nv::Path::Path

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 127 · function

```
nv::Path::Path(int size_hint)
```

AST · строки 127–127

```
127 Инициализирует — : StringBuilder(size_hint)
127 Пустое тело функции.
```

<a id="sym-2089589"></a>

## nv::Path::Path

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 128 · function

```
nv::Path::Path(const char * str)
```

AST · строки 128–128

```
128 Инициализирует — : StringBuilder(str)
128 Пустое тело функции.
```

<a id="sym-2089590"></a>

## nv::Path::Path

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 129 · function

```
nv::Path::Path(const Path & path)
```

AST · строки 129–129

```
129 Инициализирует — : StringBuilder(path)
129 Пустое тело функции.
```

<a id="sym-2089591"></a>

## nv::Path::fileName

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 131 · prototype

```
const char * nv::Path::fileName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089592"></a>

## nv::Path::extension

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 132 · prototype

```
const char * nv::Path::extension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089593"></a>

## nv::Path::translatePath

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 134 · prototype

```
void nv::Path::translatePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089594"></a>

## nv::Path::stripFileName

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 136 · prototype

```
void nv::Path::stripFileName()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089595"></a>

## nv::Path::stripExtension

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 137 · prototype

```
void nv::Path::stripExtension()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089596"></a>

## nv::Path::separator

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 140 · prototype

```
NVCORE_API char nv::Path::separator()
```

Комментарий исходника

```
statics
```

<a id="sym-2089597"></a>

## nv::Path::fileName

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 141 · prototype

```
NVCORE_API const char * nv::Path::fileName(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089598"></a>

## nv::Path::extension

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 142 · prototype

```
NVCORE_API const char * nv::Path::extension(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089599"></a>

## nv::String::String

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 152 · function

```
nv::String::String()
```

Выполняет присваивание data из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в data значение NULL
```

<a id="sym-2089600"></a>

## nv::String::String

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 158 · function

```
nv::String::String(const String & str)
```

AST · строки 158–162

```
160 Записывает в data значение str.data
161 Если (data != NULL)
161   Вызывает addRef()
```

<a id="sym-2089601"></a>

## nv::String::String

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 165 · function

```
nv::String::String(const char * str)
```

Передаёт управление setString с аргументами str. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает setString(str)
```

<a id="sym-2089602"></a>

## nv::String::String

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 171 · function

```
nv::String::String(const char * str,int length)
```

Передаёт управление setString с аргументами str, length. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает setString(str, length)
```

<a id="sym-2089603"></a>

## nv::String::String

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 177 · function

```
nv::String::String(const StringBuilder & str)
```

Передаёт управление setString с аргументами str. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает setString(str)
```

<a id="sym-2089604"></a>

## nv::String::~String

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 183 · function

```
nv::String::~String()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает release()
```

<a id="sym-2089605"></a>

## nv::String::clone

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 188 · prototype

```
String nv::String::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089606"></a>

## nv::String::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 191 · function

```
const String & nv::String::operator =(const char * str)
```

Границы Ctags · строки 191–196

```
193 Вызывает release()
194 Вызывает setString( str )
195 Возвращает *this
```

<a id="sym-2089607"></a>

## nv::String::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 199 · function

```
const String & nv::String::operator =(const StringBuilder & str)
```

Границы Ctags · строки 199–204

```
201 Вызывает release()
202 Вызывает setString( str )
203 Возвращает *this
```

<a id="sym-2089608"></a>

## nv::String::operator =

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 207 · function

```
String & nv::String::operator =(const String & str)
```

Границы Ctags · строки 207–216

```
209 Если (str.data != data)
211   Вызывает release()
212   Записывает в data значение str.data
213   Вызывает addRef()
215 Возвращает *this
```

<a id="sym-2089609"></a>

## nv::String::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 219 · function

```
bool nv::String::operator ==(const String & str) const
```

AST · строки 219–228

```
221 Если ( str.data == data )
222   Возвращает true
224 Если ((data == NULL) != (str.data == NULL))
225   Возвращает false
227 Возвращает strcmp(data, str.data) == 0
```

<a id="sym-2089610"></a>

## nv::String::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 231 · function

```
bool nv::String::operator ==(const char * str) const
```

AST · строки 231–238

```
233 Вызывает nvCheck(str != NULL)
234 Если (data == NULL)
235   Возвращает false
237 Возвращает strcmp(data, str) == 0
```

<a id="sym-2089611"></a>

## nv::String::operator !=

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 241 · function

```
bool nv::String::operator !=(const String & str) const
```

AST · строки 241–250

```
243 Если ( str.data == data )
244   Возвращает false
246 Если ((data == NULL) != (str.data == NULL))
247   Возвращает true
249 Возвращает strcmp(data, str.data) != 0
```

<a id="sym-2089612"></a>

## nv::String::operator !=

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 253 · function

```
bool nv::String::operator !=(const char * str) const
```

AST · строки 253–260

```
255 Вызывает nvCheck(str != NULL)
256 Если (data == NULL)
257   Возвращает false
259 Возвращает strcmp(data, str) != 0
```

<a id="sym-2089613"></a>

## nv::String::isNull

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 263 · function

```
bool nv::String::isNull() const
```

Результат определяет оператор == для левого операнда data и правого операнда NULL.

AST · строки 263–263

```
263 Возвращает data == NULL
```

<a id="sym-2089614"></a>

## nv::String::length

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 266 · function

```
uint nv::String::length() const
```

AST · строки 266–266

```
266 Вызывает nvDebugCheck(data != NULL)
266 Возвращает uint(strlen(data))
```

<a id="sym-2089615"></a>

## nv::String::hash

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 269 · function

```
uint nv::String::hash() const
```

AST · строки 269–269

```
269 Вызывает nvDebugCheck(data != NULL)
269 Возвращает strHash(data)
```

<a id="sym-2089616"></a>

## nv::String::operator const char*

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 272 · function

```
nv::String::operator const char*() const
```

Границы Ctags · строки 272–272

```
272 Возвращает data
```

<a id="sym-2089617"></a>

## nv::String::str

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 275 · function

```
const char * nv::String::str() const
```

AST · строки 275–275

```
275 Возвращает data
```

<a id="sym-2089618"></a>

## nv::String::addRef

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 281 · function

```
void nv::String::addRef()
```

AST · строки 281–287

```
283 Если (data != NULL)
285   Вызывает setRefCount(getRefCount() + 1)
```

<a id="sym-2089619"></a>

## nv::String::release

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 290 · function

```
void nv::String::release()
```

AST · строки 290–301

```
292 Если (data != NULL)
294   Объявляет — const uint16 count = getRefCount();
295   Вызывает setRefCount(count - 1)
296   Если (count - 1 == 0)
297     Вызывает mem::free(data - 2)
298     Записывает в data значение NULL
```

<a id="sym-2089620"></a>

## nv::String::getRefCount

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 303 · function

```
uint16 nv::String::getRefCount() const
```

AST · строки 303–307

```
305 Вызывает nvDebugCheck(data != NULL)
306 Возвращает *reinterpret_cast<const uint16 *>(data - 2)
```

<a id="sym-2089621"></a>

## nv::String::setRefCount

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 309 · function

```
void nv::String::setRefCount(uint16 count)
```

AST · строки 309–313

```
310 Вызывает nvDebugCheck(data != NULL)
311 Вызывает nvCheck(count < 0xFFFF)
312 Записывает в *reinterpret_cast<uint16 *>(const_cast<char *>(data - 2)) значение uint16(count)
```

<a id="sym-2089622"></a>

## nv::String::setData

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 315 · function

```
void nv::String::setData(const char * str)
```

AST · строки 315–317

```
316 Записывает в data значение str + 2
```

<a id="sym-2089623"></a>

## nv::String::allocString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 319 · function

```
void nv::String::allocString(const char * str)
```

AST · строки 319–322

```
321 Вызывает allocString(str, (int)strlen(str))
```

<a id="sym-2089624"></a>

## nv::String::allocString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 324 · function

```
void nv::String::allocString(const char * str,int len)
```

AST · строки 324–336

```
326 Объявляет — const char * ptr = static_cast<const char *>(mem::malloc(2 + len + 1));
328 Вызывает setData( ptr )
329 Вызывает setRefCount( 0 )
332 Вызывает strCpy(const_cast<char *>(data), len+1, str, len)
335 Записывает в const_cast<char *>(data)[len] значение '\0'
```

<a id="sym-2089625"></a>

## nv::String::setString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 338 · prototype

```
void nv::String::setString(const char * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 167](symbols-2090.md#sym-2089601) · [строка 173](symbols-2090.md#sym-2089602) · [строка 179](symbols-2090.md#sym-2089603) · [строка 194](symbols-2090.md#sym-2089606)

<a id="sym-2089626"></a>

## nv::String::setString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 339 · prototype

```
void nv::String::setString(const char * str,int length)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 167](symbols-2090.md#sym-2089601) · [строка 173](symbols-2090.md#sym-2089602) · [строка 179](symbols-2090.md#sym-2089603) · [строка 194](symbols-2090.md#sym-2089606)

<a id="sym-2089627"></a>

## nv::String::setString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 340 · prototype

```
void nv::String::setString(const StringBuilder & str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 167](symbols-2090.md#sym-2089601) · [строка 173](symbols-2090.md#sym-2089602) · [строка 179](symbols-2090.md#sym-2089603) · [строка 194](symbols-2090.md#sym-2089606)

<a id="sym-2089628"></a>

## nv::swap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/StrLib.h, строка 343 · function

```
void nv::swap(String & a,String & b)
```

Передаёт управление swap с аргументами a.data, b.data. Сам вызов записан как отдельная инструкция.

AST · строки 343–345

```
344 Вызывает swap(a.data, b.data)
```

<a id="sym-2089629"></a>

## nv::Stream::getSystemByteOrder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 22 · function

```
ByteOrder nv::Stream::getSystemByteOrder()
```

AST · строки 22–28

```
23 Ветка препроцессора — # if NV_LITTLE_ENDIAN
24   Возвращает LittleEndian
25   Ветка препроцессора — # else
26     Возвращает BigEndian
```

<a id="sym-2089630"></a>

## nv::Stream::Stream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 32 · function

```
nv::Stream::Stream()
```

AST · строки 32–32

```
32 Инициализирует — : m_byteOrder(LittleEndian)
32 Пустое тело функции.
```

<a id="sym-2089631"></a>

## nv::Stream::~Stream

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 35 · function

```
nv::Stream::~Stream()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-2089632"></a>

## nv::Stream::setByteOrder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 38 · function

```
void nv::Stream::setByteOrder(ByteOrder bo)
```

Выполняет присваивание m_byteOrder из bo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в m_byteOrder значение bo
```

<a id="sym-2089633"></a>

## nv::Stream::byteOrder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 41 · function

```
ByteOrder nv::Stream::byteOrder() const
```

AST · строки 41–41

```
41 Возвращает m_byteOrder
```

<a id="sym-2089634"></a>

## nv::Stream::serialize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 45 · prototype

```
uint nv::Stream::serialize(void * data,uint len)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089635"></a>

## nv::Stream::seek

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 48 · prototype

```
void nv::Stream::seek(uint pos)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089636"></a>

## nv::Stream::tell

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 51 · prototype

```
uint nv::Stream::tell() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089637"></a>

## nv::Stream::size

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 54 · prototype

```
uint nv::Stream::size() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089638"></a>

## nv::Stream::isError

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 57 · prototype

```
bool nv::Stream::isError() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089639"></a>

## nv::Stream::clearError

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 60 · prototype

```
void nv::Stream::clearError()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089640"></a>

## nv::Stream::isAtEnd

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 63 · prototype

```
bool nv::Stream::isAtEnd() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089641"></a>

## nv::Stream::isSeekable

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 66 · prototype

```
bool nv::Stream::isSeekable() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089642"></a>

## nv::Stream::isLoading

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 69 · prototype

```
bool nv::Stream::isLoading() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089643"></a>

## nv::Stream::isSaving

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 72 · prototype

```
bool nv::Stream::isSaving() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089644"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 76 · function

```
Stream & nv::operator <<(Stream & s,bool & c)
```

Границы Ctags · строки 76–87

```
77 Ветка препроцессора — # if NV_OS_DARWIN
78   Вызывает nvStaticCheck(sizeof(bool) == 4)
79   Объявляет — uint8 b = c ? 1 : 0;
80   Вызывает s.serialize( &b, 1 )
81   Записывает в c значение (b == 1)
82   Ветка препроцессора — # else
83     Вызывает nvStaticCheck(sizeof(bool) == 1)
84     Вызывает s.serialize( &c, 1 )
86 Возвращает s
```

<a id="sym-2089645"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 88 · function

```
Stream & nv::operator <<(Stream & s,char & c)
```

Границы Ctags · строки 88–92

```
89 Вызывает nvStaticCheck(sizeof(char) == 1)
90 Вызывает s.serialize( &c, 1 )
91 Возвращает s
```

<a id="sym-2089646"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 93 · function

```
Stream & nv::operator <<(Stream & s,uint8 & c)
```

Границы Ctags · строки 93–97

```
94 Вызывает nvStaticCheck(sizeof(uint8) == 1)
95 Вызывает s.serialize( &c, 1 )
96 Возвращает s
```

<a id="sym-2089647"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 98 · function

```
Stream & nv::operator <<(Stream & s,int8 & c)
```

Границы Ctags · строки 98–102

```
99 Вызывает nvStaticCheck(sizeof(int8) == 1)
100 Вызывает s.serialize( &c, 1 )
101 Возвращает s
```

<a id="sym-2089648"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 103 · function

```
Stream & nv::operator <<(Stream & s,uint16 & c)
```

Границы Ctags · строки 103–106

```
104 Вызывает nvStaticCheck(sizeof(uint16) == 2)
105 Возвращает s.byteOrderSerialize( &c, 2 )
```

<a id="sym-2089649"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 107 · function

```
Stream & nv::operator <<(Stream & s,int16 & c)
```

Границы Ctags · строки 107–110

```
108 Вызывает nvStaticCheck(sizeof(int16) == 2)
109 Возвращает s.byteOrderSerialize( &c, 2 )
```

<a id="sym-2089650"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 111 · function

```
Stream & nv::operator <<(Stream & s,uint32 & c)
```

Границы Ctags · строки 111–114

```
112 Вызывает nvStaticCheck(sizeof(uint32) == 4)
113 Возвращает s.byteOrderSerialize( &c, 4 )
```

<a id="sym-2089651"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 115 · function

```
Stream & nv::operator <<(Stream & s,int32 & c)
```

Границы Ctags · строки 115–118

```
116 Вызывает nvStaticCheck(sizeof(int32) == 4)
117 Возвращает s.byteOrderSerialize( &c, 4 )
```

<a id="sym-2089652"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 119 · function

```
Stream & nv::operator <<(Stream & s,uint64 & c)
```

Границы Ctags · строки 119–122

```
120 Вызывает nvStaticCheck(sizeof(uint64) == 8)
121 Возвращает s.byteOrderSerialize( &c, 8 )
```

<a id="sym-2089653"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 123 · function

```
Stream & nv::operator <<(Stream & s,int64 & c)
```

Границы Ctags · строки 123–126

```
124 Вызывает nvStaticCheck(sizeof(int64) == 8)
125 Возвращает s.byteOrderSerialize( &c, 8 )
```

<a id="sym-2089654"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 127 · function

```
Stream & nv::operator <<(Stream & s,float & c)
```

Границы Ctags · строки 127–130

```
128 Вызывает nvStaticCheck(sizeof(float) == 4)
129 Возвращает s.byteOrderSerialize( &c, 4 )
```

<a id="sym-2089655"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 131 · function

```
Stream & nv::operator <<(Stream & s,double & c)
```

Границы Ctags · строки 131–134

```
132 Вызывает nvStaticCheck(sizeof(double) == 8)
133 Возвращает s.byteOrderSerialize( &c, 8 )
```

<a id="sym-2089656"></a>

## nv::Stream::byteOrderSerialize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Stream.h, строка 139 · function

```
Stream & nv::Stream::byteOrderSerialize(void * v,uint len)
```

Границы Ctags · строки 139–149

```
140 Если ( m_byteOrder == getSystemByteOrder() )
141   Вызывает serialize( v, len )
143 Иначе
144   Цикл — for( uint i = len; i > 0; i-- )
145     Вызывает serialize( (uint8 *)v + i - 1, 1 )
148 Возвращает *this
```

<a id="sym-2089657"></a>

## nv::TextReader::TextReader

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextReader.h, строка 18 · function

```
nv::TextReader::TextReader(Stream * stream)
```

AST · строки 18–21

```
18 Инициализирует — : m_stream(stream), m_text(512)
19 Вызывает nvCheck(stream != NULL)
20 Вызывает nvCheck(stream->isLoading())
```

<a id="sym-2089658"></a>

## nv::TextReader::peek

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextReader.h, строка 23 · prototype

```
char nv::TextReader::peek()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089659"></a>

## nv::TextReader::read

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextReader.h, строка 24 · prototype

```
char nv::TextReader::read()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089660"></a>

## nv::TextReader::readToEnd

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextReader.h, строка 26 · prototype

```
const char * nv::TextReader::readToEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089661"></a>

## nv::TextReader::readLine

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextReader.h, строка 29 · prototype

```
const char * nv::TextReader::readLine()
```

Комментарий исходника

```
Returns a temporary string.
```

<a id="sym-2089662"></a>

## nv::TextWriter::TextWriter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 18 · prototype

```
nv::TextWriter::TextWriter(Stream * s)
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается TextWriter(Stream * s). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089663"></a>

## nv::TextWriter::writeString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 20 · prototype

```
void nv::TextWriter::writeString(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089664"></a>

## nv::TextWriter::writeString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 21 · prototype

```
void nv::TextWriter::writeString(const char * str,uint len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089665"></a>

## nv::TextWriter::write

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 22 · prototype

```
void nv::TextWriter::write(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089666"></a>

## nv::TextWriter::write

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 23 · prototype

```
void nv::TextWriter::write(const char * format,va_list arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089667"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 35 · function

```
TextWriter & nv::operator <<(TextWriter & tw,int i)
```

Границы Ctags · строки 35–39

```
37 Вызывает tw.write("%d", i)
38 Возвращает tw
```

<a id="sym-2089668"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 41 · function

```
TextWriter & nv::operator <<(TextWriter & tw,uint i)
```

Границы Ctags · строки 41–45

```
43 Вызывает tw.write("%u", i)
44 Возвращает tw
```

<a id="sym-2089669"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 47 · function

```
TextWriter & nv::operator <<(TextWriter & tw,float f)
```

Границы Ctags · строки 47–51

```
49 Вызывает tw.write("%f", f)
50 Возвращает tw
```

<a id="sym-2089670"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/TextWriter.h, строка 53 · function

```
TextWriter & nv::operator <<(TextWriter & tw,const char * str)
```

Границы Ctags · строки 53–57

```
55 Вызывает tw.writeString(str)
56 Возвращает tw
```

<a id="sym-2089671"></a>

## nv::Token::Token

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 17 · prototype

```
nv::Token::Token()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается Token(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089672"></a>

## nv::Token::Token

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 18 · prototype

```
nv::Token::Token(const Token & token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089673"></a>

## nv::Token::Token

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 19 · prototype

```
nv::Token::Token(const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089674"></a>

## nv::Token::operator ==

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 21 · prototype

```
bool nv::Token::operator ==(const char * str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089675"></a>

## nv::Token::operator !=

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 22 · prototype

```
bool nv::Token::operator !=(const char * str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089676"></a>

## nv::Token::isNull

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 24 · prototype

```
bool nv::Token::isNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089677"></a>

## nv::Token::toFloat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 26 · prototype

```
float nv::Token::toFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089678"></a>

## nv::Token::toInt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 27 · prototype

```
int nv::Token::toInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089679"></a>

## nv::Token::toUnsignedInt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 28 · prototype

```
uint nv::Token::toUnsignedInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089680"></a>

## nv::Token::toString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 29 · prototype

```
String nv::Token::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089681"></a>

## nv::Token::parse

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 31 · prototype

```
bool nv::Token::parse(const char * format,int count,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089682"></a>

## nv::TokenizerException::TokenizerException

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 42 · function

```
nv::TokenizerException::TokenizerException(int line,int column)
```

AST · строки 42–42

```
42 Инициализирует — : m_line(line), m_column(column)
42 Пустое тело функции.
```

<a id="sym-2089683"></a>

## nv::TokenizerException::line

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 44 · function

```
int nv::TokenizerException::line() const
```

AST · строки 44–44

```
44 Возвращает m_line
```

<a id="sym-2089684"></a>

## nv::TokenizerException::column

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 45 · function

```
int nv::TokenizerException::column() const
```

AST · строки 45–45

```
45 Возвращает m_column
```

<a id="sym-2089685"></a>

## nv::Tokenizer::Tokenizer

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 60 · prototype

```
nv::Tokenizer::Tokenizer(Stream * stream)
```

Вхождение вызова · строки 60–60

```
60 В теле другой функции вызывается Tokenizer(Stream * stream). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089686"></a>

## nv::Tokenizer::nextLine

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 62 · prototype

```
bool nv::Tokenizer::nextLine(bool skipEmptyLines=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089687"></a>

## nv::Tokenizer::nextToken

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 63 · prototype

```
bool nv::Tokenizer::nextToken(bool skipEndOfLine=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089688"></a>

## nv::Tokenizer::token

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 65 · function

```
const Token & nv::Tokenizer::token() const
```

Границы Ctags · строки 65–65

```
65 Возвращает m_token
```

<a id="sym-2089689"></a>

## nv::Tokenizer::lineNumber

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 67 · function

```
int nv::Tokenizer::lineNumber() const
```

AST · строки 67–67

```
67 Возвращает m_lineNumber
```

<a id="sym-2089690"></a>

## nv::Tokenizer::columnNumber

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 68 · function

```
int nv::Tokenizer::columnNumber() const
```

AST · строки 68–68

```
68 Возвращает m_columnNumber
```

<a id="sym-2089691"></a>

## nv::Tokenizer::setDelimiters

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 70 · function

```
void nv::Tokenizer::setDelimiters(const char * str)
```

Выполняет присваивание m_delimiters из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в m_delimiters значение str
```

<a id="sym-2089692"></a>

## nv::Tokenizer::delimiters

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 71 · function

```
const char * nv::Tokenizer::delimiters() const
```

AST · строки 71–71

```
71 Возвращает m_delimiters
```

<a id="sym-2089693"></a>

## nv::Tokenizer::setSpaces

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 73 · function

```
void nv::Tokenizer::setSpaces(const char * str)
```

Выполняет присваивание m_spaces из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в m_spaces значение str
```

<a id="sym-2089694"></a>

## nv::Tokenizer::spaces

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 74 · function

```
const char * nv::Tokenizer::spaces() const
```

AST · строки 74–74

```
74 Возвращает m_spaces
```

<a id="sym-2089695"></a>

## nv::Tokenizer::readChar

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 77 · prototype

```
char nv::Tokenizer::readChar()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089696"></a>

## nv::Tokenizer::readLine

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 78 · prototype

```
bool nv::Tokenizer::readLine()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089697"></a>

## nv::Tokenizer::readToken

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 79 · prototype

```
bool nv::Tokenizer::readToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089698"></a>

## nv::Tokenizer::skipSpaces

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 80 · prototype

```
void nv::Tokenizer::skipSpaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089699"></a>

## nv::Tokenizer::isSpace

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 81 · prototype

```
bool nv::Tokenizer::isSpace(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089700"></a>

## nv::Tokenizer::isDelimiter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/Tokenizer.h, строка 82 · prototype

```
bool nv::Tokenizer::isDelimiter(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089701"></a>

## POSH_GetArchString

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 890 · prototype

```
const char * POSH_GetArchString(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089702"></a>

## POSH_LittleFloatBits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 894 · prototype

```
posh_u32_t POSH_LittleFloatBits(float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089703"></a>

## POSH_BigFloatBits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 895 · prototype

```
posh_u32_t POSH_BigFloatBits(float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089704"></a>

## POSH_FloatFromLittleBits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 896 · prototype

```
float POSH_FloatFromLittleBits(posh_u32_t bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089705"></a>

## POSH_FloatFromBigBits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 897 · prototype

```
float POSH_FloatFromBigBits(posh_u32_t bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089706"></a>

## POSH_DoubleBits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 899 · prototype

```
void POSH_DoubleBits(double d,posh_byte_t dst[8])
```

Реализация для этой записи пока не установлена.

<a id="sym-2089707"></a>

## POSH_DoubleFromBits

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 900 · prototype

```
double POSH_DoubleFromBits(const posh_byte_t src[8])
```

Реализация для этой записи пока не установлена.

<a id="sym-2089708"></a>

## POSH_SwapU16

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 920 · prototype

```
posh_u16_t POSH_SwapU16(posh_u16_t u)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089709"></a>

## POSH_SwapI16

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 921 · prototype

```
posh_i16_t POSH_SwapI16(posh_i16_t u)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089710"></a>

## POSH_SwapU32

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 922 · prototype

```
posh_u32_t POSH_SwapU32(posh_u32_t u)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089711"></a>

## POSH_SwapI32

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 923 · prototype

```
posh_i32_t POSH_SwapI32(posh_i32_t u)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089712"></a>

## POSH_SwapU64

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 927 · prototype

```
posh_u64_t POSH_SwapU64(posh_u64_t u)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089713"></a>

## POSH_SwapI64

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 928 · prototype

```
posh_i64_t POSH_SwapI64(posh_i64_t u)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089714"></a>

## POSH_WriteU16ToLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 932 · prototype

```
posh_u16_t * POSH_WriteU16ToLittle(void * dst,posh_u16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089715"></a>

## POSH_WriteI16ToLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 933 · prototype

```
posh_i16_t * POSH_WriteI16ToLittle(void * dst,posh_i16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089716"></a>

## POSH_WriteU32ToLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 934 · prototype

```
posh_u32_t * POSH_WriteU32ToLittle(void * dst,posh_u32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089717"></a>

## POSH_WriteI32ToLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 935 · prototype

```
posh_i32_t * POSH_WriteI32ToLittle(void * dst,posh_i32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089718"></a>

## POSH_WriteU16ToBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 937 · prototype

```
posh_u16_t * POSH_WriteU16ToBig(void * dst,posh_u16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089719"></a>

## POSH_WriteI16ToBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 938 · prototype

```
posh_i16_t * POSH_WriteI16ToBig(void * dst,posh_i16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089720"></a>

## POSH_WriteU32ToBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 939 · prototype

```
posh_u32_t * POSH_WriteU32ToBig(void * dst,posh_u32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089721"></a>

## POSH_WriteI32ToBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 940 · prototype

```
posh_i32_t * POSH_WriteI32ToBig(void * dst,posh_i32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089722"></a>

## POSH_ReadU16FromLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 942 · prototype

```
posh_u16_t POSH_ReadU16FromLittle(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089723"></a>

## POSH_ReadI16FromLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 943 · prototype

```
posh_i16_t POSH_ReadI16FromLittle(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089724"></a>

## POSH_ReadU32FromLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 944 · prototype

```
posh_u32_t POSH_ReadU32FromLittle(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089725"></a>

## POSH_ReadI32FromLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 945 · prototype

```
posh_i32_t POSH_ReadI32FromLittle(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089726"></a>

## POSH_ReadU16FromBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 947 · prototype

```
posh_u16_t POSH_ReadU16FromBig(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089727"></a>

## POSH_ReadI16FromBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 948 · prototype

```
posh_i16_t POSH_ReadI16FromBig(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089728"></a>

## POSH_ReadU32FromBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 949 · prototype

```
posh_u32_t POSH_ReadU32FromBig(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089729"></a>

## POSH_ReadI32FromBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 950 · prototype

```
posh_i32_t POSH_ReadI32FromBig(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089730"></a>

## POSH_WriteU64ToLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 953 · prototype

```
posh_u64_t * POSH_WriteU64ToLittle(void * dst,posh_u64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089731"></a>

## POSH_WriteI64ToLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 954 · prototype

```
posh_i64_t * POSH_WriteI64ToLittle(void * dst,posh_i64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089732"></a>

## POSH_WriteU64ToBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 955 · prototype

```
posh_u64_t * POSH_WriteU64ToBig(void * dst,posh_u64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089733"></a>

## POSH_WriteI64ToBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 956 · prototype

```
posh_i64_t * POSH_WriteI64ToBig(void * dst,posh_i64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089734"></a>

## POSH_ReadU64FromLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 958 · prototype

```
posh_u64_t POSH_ReadU64FromLittle(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089735"></a>

## POSH_ReadI64FromLittle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 959 · prototype

```
posh_i64_t POSH_ReadI64FromLittle(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089736"></a>

## POSH_ReadU64FromBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 960 · prototype

```
posh_u64_t POSH_ReadU64FromBig(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089737"></a>

## POSH_ReadI64FromBig

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvcore/poshlib/posh.h, строка 961 · prototype

```
posh_i64_t POSH_ReadI64FromBig(const void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089738"></a>

## nv::BlockDXT1::isFourColorMode

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 47 · prototype

```
bool nv::BlockDXT1::isFourColorMode() const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089747)

<a id="sym-2089739"></a>

## nv::BlockDXT1::evaluatePalette

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 49 · prototype

```
uint nv::BlockDXT1::evaluatePalette(Color32 color_array[4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089740"></a>

## nv::BlockDXT1::evaluatePaletteFast

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 50 · prototype

```
uint nv::BlockDXT1::evaluatePaletteFast(Color32 color_array[4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089741"></a>

## nv::BlockDXT1::evaluatePalette3

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 51 · prototype

```
void nv::BlockDXT1::evaluatePalette3(Color32 color_array[4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089742"></a>

## nv::BlockDXT1::evaluatePalette4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 52 · prototype

```
void nv::BlockDXT1::evaluatePalette4(Color32 color_array[4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089743"></a>

## nv::BlockDXT1::decodeBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 54 · prototype

```
void nv::BlockDXT1::decodeBlock(ColorBlock * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089744"></a>

## nv::BlockDXT1::setIndices

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 56 · prototype

```
void nv::BlockDXT1::setIndices(int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089745"></a>

## nv::BlockDXT1::flip4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 58 · prototype

```
void nv::BlockDXT1::flip4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089746"></a>

## nv::BlockDXT1::flip2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 59 · prototype

```
void nv::BlockDXT1::flip2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089747"></a>

## nv::BlockDXT1::isFourColorMode

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 63 · function

```
bool nv::BlockDXT1::isFourColorMode() const
```

Результат определяет оператор > для левого операнда col0.u и правого операнда col1.u.

AST · строки 63–66

```
65 Возвращает col0.u > col1.u
```

<a id="sym-2089748"></a>

## nv::AlphaBlockDXT3::decodeBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 94 · prototype

```
void nv::AlphaBlockDXT3::decodeBlock(ColorBlock * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089749"></a>

## nv::AlphaBlockDXT3::flip4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 96 · prototype

```
void nv::AlphaBlockDXT3::flip4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089750"></a>

## nv::AlphaBlockDXT3::flip2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 97 · prototype

```
void nv::AlphaBlockDXT3::flip2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089751"></a>

## nv::BlockDXT3::decodeBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 107 · prototype

```
void nv::BlockDXT3::decodeBlock(ColorBlock * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089752"></a>

## nv::BlockDXT3::flip4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 109 · prototype

```
void nv::BlockDXT3::flip4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089753"></a>

## nv::BlockDXT3::flip2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 110 · prototype

```
void nv::BlockDXT3::flip2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089754"></a>

## nv::AlphaBlockDXT5::evaluatePalette

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 141 · prototype

```
void nv::AlphaBlockDXT5::evaluatePalette(uint8 alpha[8]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089755"></a>

## nv::AlphaBlockDXT5::evaluatePalette8

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 142 · prototype

```
void nv::AlphaBlockDXT5::evaluatePalette8(uint8 alpha[8]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089756"></a>

## nv::AlphaBlockDXT5::evaluatePalette6

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 143 · prototype

```
void nv::AlphaBlockDXT5::evaluatePalette6(uint8 alpha[8]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089757"></a>

## nv::AlphaBlockDXT5::indices

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 144 · prototype

```
void nv::AlphaBlockDXT5::indices(uint8 index_array[16]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089758"></a>

## nv::AlphaBlockDXT5::index

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 146 · prototype

```
uint nv::AlphaBlockDXT5::index(uint index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089759"></a>

## nv::AlphaBlockDXT5::setIndex

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 147 · prototype

```
void nv::AlphaBlockDXT5::setIndex(uint index,uint value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089760"></a>

## nv::AlphaBlockDXT5::decodeBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 149 · prototype

```
void nv::AlphaBlockDXT5::decodeBlock(ColorBlock * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089761"></a>

## nv::AlphaBlockDXT5::flip4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 151 · prototype

```
void nv::AlphaBlockDXT5::flip4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089762"></a>

## nv::AlphaBlockDXT5::flip2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 152 · prototype

```
void nv::AlphaBlockDXT5::flip2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089763"></a>

## nv::BlockDXT5::decodeBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 162 · prototype

```
void nv::BlockDXT5::decodeBlock(ColorBlock * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089764"></a>

## nv::BlockDXT5::flip4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 164 · prototype

```
void nv::BlockDXT5::flip4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089765"></a>

## nv::BlockDXT5::flip2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 165 · prototype

```
void nv::BlockDXT5::flip2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089766"></a>

## nv::BlockATI1::decodeBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 173 · prototype

```
void nv::BlockATI1::decodeBlock(ColorBlock * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089767"></a>

## nv::BlockATI1::flip4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 175 · prototype

```
void nv::BlockATI1::flip4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089768"></a>

## nv::BlockATI1::flip2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 176 · prototype

```
void nv::BlockATI1::flip2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089769"></a>

## nv::BlockATI2::decodeBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 185 · prototype

```
void nv::BlockATI2::decodeBlock(ColorBlock * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089770"></a>

## nv::BlockATI2::flip4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 187 · prototype

```
void nv::BlockATI2::flip4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089771"></a>

## nv::BlockATI2::flip2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 188 · prototype

```
void nv::BlockATI2::flip2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089772"></a>

## nv::BlockCTX1::evaluatePalette

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 201 · prototype

```
void nv::BlockCTX1::evaluatePalette(Color32 color_array[4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089773"></a>

## nv::BlockCTX1::setIndices

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 202 · prototype

```
void nv::BlockCTX1::setIndices(int * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089774"></a>

## nv::BlockCTX1::decodeBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 204 · prototype

```
void nv::BlockCTX1::decodeBlock(ColorBlock * block) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089775"></a>

## nv::BlockCTX1::flip4

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 206 · prototype

```
void nv::BlockCTX1::flip4()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089776"></a>

## nv::BlockCTX1::flip2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 207 · prototype

```
void nv::BlockCTX1::flip2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089777"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 212 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & stream,BlockDXT1 & block)
```

Комментарий исходника

```
Serialization functions.
```

<a id="sym-2089778"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 213 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & stream,AlphaBlockDXT3 & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089779"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 214 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & stream,BlockDXT3 & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089780"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 215 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & stream,AlphaBlockDXT5 & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089781"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 216 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & stream,BlockDXT5 & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089782"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 217 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & stream,BlockATI1 & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089783"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 218 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & stream,BlockATI2 & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089784"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/BlockDXT.h, строка 219 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & stream,BlockCTX1 & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089785"></a>

## nv::ColorBlock::ColorBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 15 · prototype

```
nv::ColorBlock::ColorBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089786"></a>

## nv::ColorBlock::ColorBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 16 · prototype

```
nv::ColorBlock::ColorBlock(const uint * linearImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089787"></a>

## nv::ColorBlock::ColorBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 17 · prototype

```
nv::ColorBlock::ColorBlock(const ColorBlock & block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089788"></a>

## nv::ColorBlock::ColorBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 18 · prototype

```
nv::ColorBlock::ColorBlock(const Image * img,uint x,uint y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089789"></a>

## nv::ColorBlock::init

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 20 · prototype

```
void nv::ColorBlock::init(const Image * img,uint x,uint y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089790"></a>

## nv::ColorBlock::swizzleDXT5n

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 22 · prototype

```
void nv::ColorBlock::swizzleDXT5n()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089791"></a>

## nv::ColorBlock::splatX

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 23 · prototype

```
void nv::ColorBlock::splatX()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089792"></a>

## nv::ColorBlock::splatY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 24 · prototype

```
void nv::ColorBlock::splatY()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089793"></a>

## nv::ColorBlock::isSingleColor

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 26 · prototype

```
bool nv::ColorBlock::isSingleColor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089794"></a>

## nv::ColorBlock::countUniqueColors

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 27 · prototype

```
uint nv::ColorBlock::countUniqueColors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089795"></a>

## nv::ColorBlock::averageColor

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 28 · prototype

```
Color32 nv::ColorBlock::averageColor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089796"></a>

## nv::ColorBlock::hasAlpha

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 29 · prototype

```
bool nv::ColorBlock::hasAlpha() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089797"></a>

## nv::ColorBlock::diameterRange

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 31 · prototype

```
void nv::ColorBlock::diameterRange(Color32 * start,Color32 * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089798"></a>

## nv::ColorBlock::luminanceRange

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 32 · prototype

```
void nv::ColorBlock::luminanceRange(Color32 * start,Color32 * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089799"></a>

## nv::ColorBlock::boundsRange

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 33 · prototype

```
void nv::ColorBlock::boundsRange(Color32 * start,Color32 * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089800"></a>

## nv::ColorBlock::boundsRangeAlpha

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 34 · prototype

```
void nv::ColorBlock::boundsRangeAlpha(Color32 * start,Color32 * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089801"></a>

## nv::ColorBlock::sortColorsByAbsoluteValue

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 36 · prototype

```
void nv::ColorBlock::sortColorsByAbsoluteValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089802"></a>

## nv::ColorBlock::computeRange

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 38 · prototype

```
void nv::ColorBlock::computeRange(const Vector3 & axis,Color32 * start,Color32 * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089803"></a>

## nv::ColorBlock::sortColors

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 39 · prototype

```
void nv::ColorBlock::sortColors(const Vector3 & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089804"></a>

## nv::ColorBlock::volume

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 41 · prototype

```
float nv::ColorBlock::volume() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089805"></a>

## nv::ColorBlock::colors

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 44 · prototype

```
const Color32 * nv::ColorBlock::colors() const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089810)

Комментарий исходника

```
Accessors
```

<a id="sym-2089806"></a>

## nv::ColorBlock::color

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 46 · prototype

```
Color32 nv::ColorBlock::color(uint i) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089811)

<a id="sym-2089807"></a>

## nv::ColorBlock::color

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 47 · prototype

```
Color32 & nv::ColorBlock::color(uint i)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089812)

<a id="sym-2089808"></a>

## nv::ColorBlock::color

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 49 · prototype

```
Color32 nv::ColorBlock::color(uint x,uint y) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089813)

<a id="sym-2089809"></a>

## nv::ColorBlock::color

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 50 · prototype

```
Color32 & nv::ColorBlock::color(uint x,uint y)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089814)

<a id="sym-2089810"></a>

## nv::ColorBlock::colors

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 60 · function

```
const Color32 * nv::ColorBlock::colors() const
```

AST · строки 60–63

```
62 Возвращает m_color
```

<a id="sym-2089811"></a>

## nv::ColorBlock::color

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 66 · function

```
Color32 nv::ColorBlock::color(uint i) const
```

AST · строки 66–70

```
68 Вызывает nvDebugCheck(i < 16)
69 Возвращает m_color[i]
```

<a id="sym-2089812"></a>

## nv::ColorBlock::color

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 73 · function

```
Color32 & nv::ColorBlock::color(uint i)
```

Границы Ctags · строки 73–77

```
75 Вызывает nvDebugCheck(i < 16)
76 Возвращает m_color[i]
```

<a id="sym-2089813"></a>

## nv::ColorBlock::color

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 80 · function

```
Color32 nv::ColorBlock::color(uint x,uint y) const
```

AST · строки 80–84

```
82 Вызывает nvDebugCheck(x < 4 && y < 4)
83 Возвращает m_color[y * 4 + x]
```

<a id="sym-2089814"></a>

## nv::ColorBlock::color

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ColorBlock.h, строка 87 · function

```
Color32 & nv::ColorBlock::color(uint x,uint y)
```

Границы Ctags · строки 87–91

```
89 Вызывает nvDebugCheck(x < 4 && y < 4)
90 Возвращает m_color[y * 4 + x]
```

<a id="sym-2089815"></a>

## nv::createConeMap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/ConeMap.h, строка 35 · prototype

```
FloatImage * nv::createConeMap(const Image * img,Vector4::Arg heightWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089816"></a>

## nv::DDSHeader::DDSHeader

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 84 · prototype

```
nv::DDSHeader::DDSHeader()
```

Комментарий исходника

```
Helper methods.
```

<a id="sym-2089817"></a>

## nv::DDSHeader::setWidth

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 86 · prototype

```
void nv::DDSHeader::setWidth(uint w)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089818"></a>

## nv::DDSHeader::setHeight

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 87 · prototype

```
void nv::DDSHeader::setHeight(uint h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089819"></a>

## nv::DDSHeader::setDepth

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 88 · prototype

```
void nv::DDSHeader::setDepth(uint d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089820"></a>

## nv::DDSHeader::setMipmapCount

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 89 · prototype

```
void nv::DDSHeader::setMipmapCount(uint count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089821"></a>

## nv::DDSHeader::setTexture2D

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 90 · prototype

```
void nv::DDSHeader::setTexture2D()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089822"></a>

## nv::DDSHeader::setTexture3D

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 91 · prototype

```
void nv::DDSHeader::setTexture3D()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089823"></a>

## nv::DDSHeader::setTextureCube

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 92 · prototype

```
void nv::DDSHeader::setTextureCube()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089824"></a>

## nv::DDSHeader::setLinearSize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 93 · prototype

```
void nv::DDSHeader::setLinearSize(uint size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089825"></a>

## nv::DDSHeader::setPitch

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 94 · prototype

```
void nv::DDSHeader::setPitch(uint pitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089826"></a>

## nv::DDSHeader::setFourCC

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 95 · prototype

```
void nv::DDSHeader::setFourCC(uint8 c0,uint8 c1,uint8 c2,uint8 c3)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089827"></a>

## nv::DDSHeader::setPixelFormat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 96 · prototype

```
void nv::DDSHeader::setPixelFormat(uint bitcount,uint rmask,uint gmask,uint bmask,uint amask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089828"></a>

## nv::DDSHeader::setDX10Format

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 97 · prototype

```
void nv::DDSHeader::setDX10Format(uint format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089829"></a>

## nv::DDSHeader::setNormalFlag

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 98 · prototype

```
void nv::DDSHeader::setNormalFlag(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089830"></a>

## nv::DDSHeader::swapBytes

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 100 · prototype

```
void nv::DDSHeader::swapBytes()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089831"></a>

## nv::DDSHeader::hasDX10Header

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 102 · prototype

```
bool nv::DDSHeader::hasDX10Header() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089832"></a>

## nv::operator <<

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 105 · prototype

```
NVIMAGE_API Stream & nv::operator <<(Stream & s,DDSHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089833"></a>

## nv::DirectDrawSurface::DirectDrawSurface

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 112 · prototype

```
nv::DirectDrawSurface::DirectDrawSurface(const char * file)
```

Вхождение вызова · строки 112–112

```
112 В теле другой функции вызывается DirectDrawSurface(const char * file). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089834"></a>

## nv::DirectDrawSurface::~DirectDrawSurface

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 113 · prototype

```
nv::DirectDrawSurface::~DirectDrawSurface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089835"></a>

## nv::DirectDrawSurface::isValid

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 115 · prototype

```
bool nv::DirectDrawSurface::isValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089836"></a>

## nv::DirectDrawSurface::isSupported

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 116 · prototype

```
bool nv::DirectDrawSurface::isSupported() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089837"></a>

## nv::DirectDrawSurface::mipmapCount

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 118 · prototype

```
uint nv::DirectDrawSurface::mipmapCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089838"></a>

## nv::DirectDrawSurface::width

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 119 · prototype

```
uint nv::DirectDrawSurface::width() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089839"></a>

## nv::DirectDrawSurface::height

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 120 · prototype

```
uint nv::DirectDrawSurface::height() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089840"></a>

## nv::DirectDrawSurface::depth

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 121 · prototype

```
uint nv::DirectDrawSurface::depth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089841"></a>

## nv::DirectDrawSurface::isTexture1D

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 122 · prototype

```
bool nv::DirectDrawSurface::isTexture1D() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089842"></a>

## nv::DirectDrawSurface::isTexture2D

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 123 · prototype

```
bool nv::DirectDrawSurface::isTexture2D() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089843"></a>

## nv::DirectDrawSurface::isTexture3D

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 124 · prototype

```
bool nv::DirectDrawSurface::isTexture3D() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089844"></a>

## nv::DirectDrawSurface::isTextureCube

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 125 · prototype

```
bool nv::DirectDrawSurface::isTextureCube() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089845"></a>

## nv::DirectDrawSurface::setNormalFlag

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 127 · prototype

```
void nv::DirectDrawSurface::setNormalFlag(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089846"></a>

## nv::DirectDrawSurface::mipmap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 129 · prototype

```
void nv::DirectDrawSurface::mipmap(Image * img,uint f,uint m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089847"></a>

## nv::DirectDrawSurface::printInfo

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 132 · prototype

```
void nv::DirectDrawSurface::printInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089848"></a>

## nv::DirectDrawSurface::blockSize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 136 · prototype

```
uint nv::DirectDrawSurface::blockSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089849"></a>

## nv::DirectDrawSurface::faceSize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 137 · prototype

```
uint nv::DirectDrawSurface::faceSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089850"></a>

## nv::DirectDrawSurface::mipmapSize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 138 · prototype

```
uint nv::DirectDrawSurface::mipmapSize(uint m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089851"></a>

## nv::DirectDrawSurface::offset

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 140 · prototype

```
uint nv::DirectDrawSurface::offset(uint f,uint m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089852"></a>

## nv::DirectDrawSurface::readLinearImage

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 142 · prototype

```
void nv::DirectDrawSurface::readLinearImage(Image * img)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089853"></a>

## nv::DirectDrawSurface::readBlockImage

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 143 · prototype

```
void nv::DirectDrawSurface::readBlockImage(Image * img)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089854"></a>

## nv::DirectDrawSurface::readBlock

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/DirectDrawSurface.h, строка 144 · prototype

```
void nv::DirectDrawSurface::readBlock(ColorBlock * rgba)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089855"></a>

## nv::Filter::Filter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 17 · prototype

```
nv::Filter::Filter(float width)
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается Filter(float width). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089856"></a>

## nv::Filter::~Filter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 18 · prototype

```
nv::Filter::~Filter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089857"></a>

## nv::Filter::width

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 20 · function

```
float nv::Filter::width() const
```

AST · строки 20–20

```
20 Возвращает m_width
```

<a id="sym-2089858"></a>

## nv::Filter::sampleDelta

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 21 · prototype

```
float nv::Filter::sampleDelta(float x,float scale) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089859"></a>

## nv::Filter::sampleBox

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 22 · prototype

```
float nv::Filter::sampleBox(float x,float scale,int samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089860"></a>

## nv::Filter::sampleTriangle

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 23 · prototype

```
float nv::Filter::sampleTriangle(float x,float scale,int samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089861"></a>

## nv::Filter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 25 · prototype

```
float nv::Filter::evaluate(float x) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2089862"></a>

## nv::BoxFilter::BoxFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 35 · prototype

```
nv::BoxFilter::BoxFilter()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается BoxFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089863"></a>

## nv::BoxFilter::BoxFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 36 · prototype

```
nv::BoxFilter::BoxFilter(float width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089864"></a>

## nv::BoxFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 37 · prototype

```
float nv::BoxFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089865"></a>

## nv::TriangleFilter::TriangleFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 44 · prototype

```
nv::TriangleFilter::TriangleFilter()
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается TriangleFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089866"></a>

## nv::TriangleFilter::TriangleFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 45 · prototype

```
nv::TriangleFilter::TriangleFilter(float width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089867"></a>

## nv::TriangleFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 46 · prototype

```
float nv::TriangleFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089868"></a>

## nv::QuadraticFilter::QuadraticFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 53 · prototype

```
nv::QuadraticFilter::QuadraticFilter()
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается QuadraticFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089869"></a>

## nv::QuadraticFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 54 · prototype

```
float nv::QuadraticFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089870"></a>

## nv::CubicFilter::CubicFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 61 · prototype

```
nv::CubicFilter::CubicFilter()
```

Вхождение вызова · строки 61–61

```
61 В теле другой функции вызывается CubicFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089871"></a>

## nv::CubicFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 62 · prototype

```
float nv::CubicFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089872"></a>

## nv::BSplineFilter::BSplineFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 69 · prototype

```
nv::BSplineFilter::BSplineFilter()
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается BSplineFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089873"></a>

## nv::BSplineFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 70 · prototype

```
float nv::BSplineFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089874"></a>

## nv::MitchellFilter::MitchellFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 78 · prototype

```
nv::MitchellFilter::MitchellFilter()
```

Вхождение вызова · строки 78–78

```
78 В теле другой функции вызывается MitchellFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089875"></a>

## nv::MitchellFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 79 · prototype

```
float nv::MitchellFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089876"></a>

## nv::MitchellFilter::setParameters

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 81 · prototype

```
void nv::MitchellFilter::setParameters(float b,float c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089877"></a>

## nv::LanczosFilter::LanczosFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 92 · prototype

```
nv::LanczosFilter::LanczosFilter()
```

Вхождение вызова · строки 92–92

```
92 В теле другой функции вызывается LanczosFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089878"></a>

## nv::LanczosFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 93 · prototype

```
float nv::LanczosFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089879"></a>

## nv::SincFilter::SincFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 100 · prototype

```
nv::SincFilter::SincFilter(float w)
```

Вхождение вызова · строки 100–100

```
100 В теле другой функции вызывается SincFilter(float w). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089880"></a>

## nv::SincFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 101 · prototype

```
float nv::SincFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089881"></a>

## nv::KaiserFilter::KaiserFilter

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 108 · prototype

```
nv::KaiserFilter::KaiserFilter(float w)
```

Вхождение вызова · строки 108–108

```
108 В теле другой функции вызывается KaiserFilter(float w). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089882"></a>

## nv::KaiserFilter::evaluate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 109 · prototype

```
float nv::KaiserFilter::evaluate(float x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089883"></a>

## nv::KaiserFilter::setParameters

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 111 · prototype

```
void nv::KaiserFilter::setParameters(float a,float stretch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089884"></a>

## nv::Kernel1::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 123 · prototype

```
nv::Kernel1::NV_FORBID_COPY(Kernel1)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089885"></a>

## nv::Kernel1::Kernel1

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 125 · prototype

```
nv::Kernel1::Kernel1(const Filter & f,int iscale,int samples=32)
```

Вхождение вызова · строки 125–125

```
125 В теле другой функции вызывается Kernel1(const Filter & f, int iscale, int samples = 32). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089886"></a>

## nv::Kernel1::~Kernel1

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 126 · prototype

```
nv::Kernel1::~Kernel1()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089887"></a>

## nv::Kernel1::valueAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 128 · function

```
float nv::Kernel1::valueAt(uint x) const
```

AST · строки 128–131

```
129 Вызывает nvDebugCheck(x < (uint)m_windowSize)
130 Возвращает m_data[x]
```

<a id="sym-2089888"></a>

## nv::Kernel1::windowSize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 133 · function

```
int nv::Kernel1::windowSize() const
```

AST · строки 133–135

```
134 Возвращает m_windowSize
```

<a id="sym-2089889"></a>

## nv::Kernel1::width

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 137 · function

```
float nv::Kernel1::width() const
```

AST · строки 137–139

```
138 Возвращает m_width
```

<a id="sym-2089890"></a>

## nv::Kernel1::debugPrint

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 141 · prototype

```
void nv::Kernel1::debugPrint()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089891"></a>

## nv::Kernel2::Kernel2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 154 · prototype

```
nv::Kernel2::Kernel2(uint width)
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается Kernel2(uint width). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089892"></a>

## nv::Kernel2::Kernel2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 155 · prototype

```
nv::Kernel2::Kernel2(const Kernel2 & k)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089893"></a>

## nv::Kernel2::~Kernel2

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 156 · prototype

```
nv::Kernel2::~Kernel2()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089894"></a>

## nv::Kernel2::normalize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 158 · prototype

```
void nv::Kernel2::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089895"></a>

## nv::Kernel2::transpose

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 159 · prototype

```
void nv::Kernel2::transpose()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089896"></a>

## nv::Kernel2::valueAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 161 · function

```
float nv::Kernel2::valueAt(uint x,uint y) const
```

AST · строки 161–163

```
162 Возвращает m_data[y * m_windowSize + x]
```

<a id="sym-2089897"></a>

## nv::Kernel2::windowSize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 165 · function

```
uint nv::Kernel2::windowSize() const
```

AST · строки 165–167

```
166 Возвращает m_windowSize
```

<a id="sym-2089898"></a>

## nv::Kernel2::initLaplacian

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 169 · prototype

```
void nv::Kernel2::initLaplacian()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089899"></a>

## nv::Kernel2::initEdgeDetection

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 170 · prototype

```
void nv::Kernel2::initEdgeDetection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089900"></a>

## nv::Kernel2::initSobel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 171 · prototype

```
void nv::Kernel2::initSobel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089901"></a>

## nv::Kernel2::initPrewitt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 172 · prototype

```
void nv::Kernel2::initPrewitt()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089902"></a>

## nv::Kernel2::initBlendedSobel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 174 · prototype

```
void nv::Kernel2::initBlendedSobel(const Vector4 & scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089903"></a>

## nv::PolyphaseKernel::NV_FORBID_COPY

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 185 · prototype

```
nv::PolyphaseKernel::NV_FORBID_COPY(PolyphaseKernel)
```

[Одноимённые определения макроса](macros.md#macro-1601)

<a id="sym-2089904"></a>

## nv::PolyphaseKernel::PolyphaseKernel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 187 · prototype

```
nv::PolyphaseKernel::PolyphaseKernel(const Filter & f,uint srcLength,uint dstLength,int samples=32)
```

Вхождение вызова · строки 187–187

```
187 В теле другой функции вызывается PolyphaseKernel(const Filter & f, uint srcLength, uint dstLength, int samples = 32). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2089905"></a>

## nv::PolyphaseKernel::~PolyphaseKernel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 188 · prototype

```
nv::PolyphaseKernel::~PolyphaseKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089906"></a>

## nv::PolyphaseKernel::windowSize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 190 · function

```
int nv::PolyphaseKernel::windowSize() const
```

AST · строки 190–192

```
191 Возвращает m_windowSize
```

<a id="sym-2089907"></a>

## nv::PolyphaseKernel::length

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 194 · function

```
uint nv::PolyphaseKernel::length() const
```

AST · строки 194–196

```
195 Возвращает m_length
```

<a id="sym-2089908"></a>

## nv::PolyphaseKernel::width

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 198 · function

```
float nv::PolyphaseKernel::width() const
```

AST · строки 198–200

```
199 Возвращает m_width
```

<a id="sym-2089909"></a>

## nv::PolyphaseKernel::valueAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 202 · function

```
float nv::PolyphaseKernel::valueAt(uint column,uint x) const
```

AST · строки 202–206

```
203 Вызывает nvDebugCheck(column < m_length)
204 Вызывает nvDebugCheck(x < (uint)m_windowSize)
205 Возвращает m_data[column * m_windowSize + x]
```

<a id="sym-2089910"></a>

## nv::PolyphaseKernel::debugPrint

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Filter.h, строка 208 · prototype

```
void nv::PolyphaseKernel::debugPrint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089911"></a>

## nv::FloatImage::FloatImage

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 37 · prototype

```
NVIMAGE_API nv::FloatImage::FloatImage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089912"></a>

## nv::FloatImage::FloatImage

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 38 · prototype

```
NVIMAGE_API nv::FloatImage::FloatImage(const Image * img)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089913"></a>

## nv::FloatImage::~FloatImage

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 39 · prototype

```
NVIMAGE_API nv::FloatImage::~FloatImage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089914"></a>

## nv::FloatImage::initFrom

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 43 · prototype

```
NVIMAGE_API void nv::FloatImage::initFrom(const Image * img)
```

Комментарий исходника

```
@{
```

<a id="sym-2089915"></a>

## nv::FloatImage::createImage

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 44 · prototype

```
NVIMAGE_API Image * nv::FloatImage::createImage(uint base_component=0,uint num=4) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089916"></a>

## nv::FloatImage::createImageGammaCorrect

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 45 · prototype

```
NVIMAGE_API Image * nv::FloatImage::createImageGammaCorrect(float gamma=2.2f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089917"></a>

## nv::FloatImage::allocate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 50 · prototype

```
NVIMAGE_API void nv::FloatImage::allocate(uint c,uint w,uint h)
```

Комментарий исходника

```
@{
```

<a id="sym-2089918"></a>

## nv::FloatImage::free

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 51 · prototype

```
NVIMAGE_API void nv::FloatImage::free()
```

Реализация для этой записи пока не установлена.

<a id="sym-2089919"></a>

## nv::FloatImage::clear

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 56 · prototype

```
NVIMAGE_API void nv::FloatImage::clear(float f=0.0f)
```

Комментарий исходника

```
@{
```

<a id="sym-2089920"></a>

## nv::FloatImage::normalize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 58 · prototype

```
NVIMAGE_API void nv::FloatImage::normalize(uint base_component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089921"></a>

## nv::FloatImage::packNormals

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 60 · prototype

```
NVIMAGE_API void nv::FloatImage::packNormals(uint base_component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089922"></a>

## nv::FloatImage::expandNormals

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 61 · prototype

```
NVIMAGE_API void nv::FloatImage::expandNormals(uint base_component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089923"></a>

## nv::FloatImage::scaleBias

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 62 · prototype

```
NVIMAGE_API void nv::FloatImage::scaleBias(uint base_component,uint num,float scale,float add)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089924"></a>

## nv::FloatImage::clamp

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 65 · prototype

```
NVIMAGE_API void nv::FloatImage::clamp(float low,float high)
```

Комментарий исходника

```
NVIMAGE_API void clamp(uint base_component, uint num);
```

<a id="sym-2089925"></a>

## nv::FloatImage::toLinear

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 67 · prototype

```
NVIMAGE_API void nv::FloatImage::toLinear(uint base_component,uint num,float gamma=2.2f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089926"></a>

## nv::FloatImage::toGamma

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 68 · prototype

```
NVIMAGE_API void nv::FloatImage::toGamma(uint base_component,uint num,float gamma=2.2f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089927"></a>

## nv::FloatImage::exponentiate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 69 · prototype

```
NVIMAGE_API void nv::FloatImage::exponentiate(uint base_component,uint num,float power)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089928"></a>

## nv::FloatImage::fastDownSample

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 72 · prototype

```
NVIMAGE_API FloatImage * nv::FloatImage::fastDownSample() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089929"></a>

## nv::FloatImage::downSample

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 73 · prototype

```
NVIMAGE_API FloatImage * nv::FloatImage::downSample(const Filter & filter,WrapMode wm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089930"></a>

## nv::FloatImage::downSample

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 74 · prototype

```
NVIMAGE_API FloatImage * nv::FloatImage::downSample(const Filter & filter,WrapMode wm,uint alpha) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089931"></a>

## nv::FloatImage::resize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 75 · prototype

```
NVIMAGE_API FloatImage * nv::FloatImage::resize(const Filter & filter,uint w,uint h,WrapMode wm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089932"></a>

## nv::FloatImage::resize

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 77 · prototype

```
NVIMAGE_API FloatImage * nv::FloatImage::resize(const Filter & filter,uint w,uint h,WrapMode wm,uint alpha) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089933"></a>

## nv::FloatImage::applyKernel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 80 · prototype

```
NVIMAGE_API float nv::FloatImage::applyKernel(const Kernel2 * k,int x,int y,uint c,WrapMode wm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089934"></a>

## nv::FloatImage::applyKernelVertical

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 81 · prototype

```
NVIMAGE_API float nv::FloatImage::applyKernelVertical(const Kernel1 * k,int x,int y,uint c,WrapMode wm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089935"></a>

## nv::FloatImage::applyKernelHorizontal

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 82 · prototype

```
NVIMAGE_API float nv::FloatImage::applyKernelHorizontal(const Kernel1 * k,int x,int y,uint c,WrapMode wm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089936"></a>

## nv::FloatImage::applyKernelVertical

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 83 · prototype

```
NVIMAGE_API void nv::FloatImage::applyKernelVertical(const PolyphaseKernel & k,int x,uint c,WrapMode wm,float * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089937"></a>

## nv::FloatImage::applyKernelHorizontal

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 84 · prototype

```
NVIMAGE_API void nv::FloatImage::applyKernelHorizontal(const PolyphaseKernel & k,int y,uint c,WrapMode wm,float * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089938"></a>

## nv::FloatImage::applyKernelVertical

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 85 · prototype

```
NVIMAGE_API void nv::FloatImage::applyKernelVertical(const PolyphaseKernel & k,int x,uint c,uint a,WrapMode wm,float * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089939"></a>

## nv::FloatImage::applyKernelHorizontal

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 86 · prototype

```
NVIMAGE_API void nv::FloatImage::applyKernelHorizontal(const PolyphaseKernel & k,int y,uint c,uint a,WrapMode wm,float * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089940"></a>

## nv::FloatImage::width

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 89 · function

```
uint nv::FloatImage::width() const
```

AST · строки 89–89

```
89 Возвращает m_width
```

<a id="sym-2089941"></a>

## nv::FloatImage::height

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 90 · function

```
uint nv::FloatImage::height() const
```

AST · строки 90–90

```
90 Возвращает m_height
```

<a id="sym-2089942"></a>

## nv::FloatImage::componentNum

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 91 · function

```
uint nv::FloatImage::componentNum() const
```

AST · строки 91–91

```
91 Возвращает m_componentNum
```

<a id="sym-2089943"></a>

## nv::FloatImage::count

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 92 · function

```
uint nv::FloatImage::count() const
```

AST · строки 92–92

```
92 Возвращает m_count
```

<a id="sym-2089944"></a>

## nv::FloatImage::channel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 97 · prototype

```
const float * nv::FloatImage::channel(uint c) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089967)

Комментарий исходника

```
@{
```

<a id="sym-2089945"></a>

## nv::FloatImage::channel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 98 · prototype

```
float * nv::FloatImage::channel(uint c)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089968)

<a id="sym-2089946"></a>

## nv::FloatImage::scanline

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 100 · prototype

```
const float * nv::FloatImage::scanline(uint y,uint c) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089969)

<a id="sym-2089947"></a>

## nv::FloatImage::scanline

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 101 · prototype

```
float * nv::FloatImage::scanline(uint y,uint c)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089970)

<a id="sym-2089948"></a>

## nv::FloatImage::setPixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 103 · prototype

```
void nv::FloatImage::setPixel(float f,uint x,uint y,uint c)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089971)

<a id="sym-2089949"></a>

## nv::FloatImage::addPixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 104 · prototype

```
void nv::FloatImage::addPixel(float f,uint x,uint y,uint c)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089972)

<a id="sym-2089950"></a>

## nv::FloatImage::pixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 105 · prototype

```
float nv::FloatImage::pixel(uint x,uint y,uint c) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089973)

<a id="sym-2089951"></a>

## nv::FloatImage::setPixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 107 · prototype

```
void nv::FloatImage::setPixel(float f,uint idx)
```

[Разбор связанной реализации](symbols-2090.md#sym-2089974)

<a id="sym-2089952"></a>

## nv::FloatImage::pixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 108 · prototype

```
float nv::FloatImage::pixel(uint idx) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089975)

<a id="sym-2089953"></a>

## nv::FloatImage::sampleNearest

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 110 · prototype

```
float nv::FloatImage::sampleNearest(float x,float y,int c,WrapMode wm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089954"></a>

## nv::FloatImage::sampleLinear

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 111 · prototype

```
float nv::FloatImage::sampleLinear(float x,float y,int c,WrapMode wm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089955"></a>

## nv::FloatImage::sampleNearestClamp

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 113 · prototype

```
float nv::FloatImage::sampleNearestClamp(float x,float y,int c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089956"></a>

## nv::FloatImage::sampleNearestRepeat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 114 · prototype

```
float nv::FloatImage::sampleNearestRepeat(float x,float y,int c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089957"></a>

## nv::FloatImage::sampleNearestMirror

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 115 · prototype

```
float nv::FloatImage::sampleNearestMirror(float x,float y,int c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089958"></a>

## nv::FloatImage::sampleLinearClamp

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 117 · prototype

```
float nv::FloatImage::sampleLinearClamp(float x,float y,int c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089959"></a>

## nv::FloatImage::sampleLinearRepeat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 118 · prototype

```
float nv::FloatImage::sampleLinearRepeat(float x,float y,int c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089960"></a>

## nv::FloatImage::sampleLinearMirror

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 119 · prototype

```
float nv::FloatImage::sampleLinearMirror(float x,float y,int c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089961"></a>

## nv::FloatImage::clone

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 123 · prototype

```
FloatImage * nv::FloatImage::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2089962"></a>

## nv::FloatImage::index

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 127 · prototype

```
uint nv::FloatImage::index(uint x,uint y) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089976)

<a id="sym-2089963"></a>

## nv::FloatImage::indexClamp

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 128 · prototype

```
uint nv::FloatImage::indexClamp(int x,int y) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089977)

<a id="sym-2089964"></a>

## nv::FloatImage::indexRepeat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 129 · prototype

```
uint nv::FloatImage::indexRepeat(int x,int y) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089979)

<a id="sym-2089965"></a>

## nv::FloatImage::indexMirror

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 130 · prototype

```
uint nv::FloatImage::indexMirror(int x,int y) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089980)

<a id="sym-2089966"></a>

## nv::FloatImage::index

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 131 · prototype

```
uint nv::FloatImage::index(int x,int y,WrapMode wm) const
```

[Разбор связанной реализации](symbols-2090.md#sym-2089981)

<a id="sym-2089967"></a>

## nv::FloatImage::channel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 145 · function

```
const float * nv::FloatImage::channel(uint c) const
```

AST · строки 145–150

```
147 Вызывает nvDebugCheck(m_mem != NULL)
148 Вызывает nvDebugCheck(c < m_componentNum)
149 Возвращает m_mem + c * m_width * m_height
```

<a id="sym-2089968"></a>

## nv::FloatImage::channel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 153 · function

```
float * nv::FloatImage::channel(uint c)
```

AST · строки 153–157

```
154 Вызывает nvDebugCheck(m_mem != NULL)
155 Вызывает nvDebugCheck(c < m_componentNum)
156 Возвращает m_mem + c * m_width * m_height
```

<a id="sym-2089969"></a>

## nv::FloatImage::scanline

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 160 · function

```
const float * nv::FloatImage::scanline(uint y,uint c) const
```

AST · строки 160–164

```
162 Вызывает nvDebugCheck(y < m_height)
163 Возвращает channel(c) + y * m_width
```

<a id="sym-2089970"></a>

## nv::FloatImage::scanline

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 167 · function

```
float * nv::FloatImage::scanline(uint y,uint c)
```

AST · строки 167–171

```
169 Вызывает nvDebugCheck(y < m_height)
170 Возвращает channel(c) + y * m_width
```

<a id="sym-2089971"></a>

## nv::FloatImage::setPixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 174 · function

```
void nv::FloatImage::setPixel(float f,uint x,uint y,uint c)
```

AST · строки 174–181

```
176 Вызывает nvDebugCheck(m_mem != NULL)
177 Вызывает nvDebugCheck(x < m_width)
178 Вызывает nvDebugCheck(y < m_height)
179 Вызывает nvDebugCheck(c < m_componentNum)
180 Записывает в m_mem[(c * m_height + y) * m_width + x] значение f
```

<a id="sym-2089972"></a>

## nv::FloatImage::addPixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 184 · function

```
void nv::FloatImage::addPixel(float f,uint x,uint y,uint c)
```

AST · строки 184–191

```
186 Вызывает nvDebugCheck(m_mem != NULL)
187 Вызывает nvDebugCheck(x < m_width)
188 Вызывает nvDebugCheck(y < m_height)
189 Вызывает nvDebugCheck(c < m_componentNum)
190 Обновляет m_mem[(c * m_height + y) * m_width + x] операцией += с f
```

<a id="sym-2089973"></a>

## nv::FloatImage::pixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 194 · function

```
float nv::FloatImage::pixel(uint x,uint y,uint c) const
```

AST · строки 194–201

```
196 Вызывает nvDebugCheck(m_mem != NULL)
197 Вызывает nvDebugCheck(x < m_width)
198 Вызывает nvDebugCheck(y < m_height)
199 Вызывает nvDebugCheck(c < m_componentNum)
200 Возвращает m_mem[(c * m_height + y) * m_width + x]
```

<a id="sym-2089974"></a>

## nv::FloatImage::setPixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 204 · function

```
void nv::FloatImage::setPixel(float f,uint idx)
```

AST · строки 204–208

```
206 Вызывает nvDebugCheck(idx < m_count)
207 Записывает в m_mem[idx] значение f
```

<a id="sym-2089975"></a>

## nv::FloatImage::pixel

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 211 · function

```
float nv::FloatImage::pixel(uint idx) const
```

AST · строки 211–215

```
213 Вызывает nvDebugCheck(idx < m_count)
214 Возвращает m_mem[idx]
```

<a id="sym-2089976"></a>

## nv::FloatImage::index

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 217 · function

```
uint nv::FloatImage::index(uint x,uint y) const
```

AST · строки 217–222

```
219 Вызывает nvDebugCheck(x < m_width)
220 Вызывает nvDebugCheck(y < m_height)
221 Возвращает y * m_width + x
```

<a id="sym-2089977"></a>

## nv::FloatImage::indexClamp

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 224 · function

```
uint nv::FloatImage::indexClamp(int x,int y) const
```

AST · строки 224–227

```
226 Возвращает nv::clamp(y, int(0), int(m_height-1)) * m_width + nv::clamp(x, int(0), int(m_width-1))
```

<a id="sym-2089978"></a>

## nv::repeat_remainder

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 229 · function

```
int nv::repeat_remainder(int a,int b)
```

AST · строки 229–233

```
231 Если (a >= 0)
231   Возвращает a % b
232 Иначе
232   Возвращает (a + 1) % b + b - 1
```

<a id="sym-2089979"></a>

## nv::FloatImage::indexRepeat

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 235 · function

```
uint nv::FloatImage::indexRepeat(int x,int y) const
```

AST · строки 235–238

```
237 Возвращает repeat_remainder(y, m_height) * m_width + repeat_remainder(x, m_width)
```

<a id="sym-2089980"></a>

## nv::FloatImage::indexMirror

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 240 · function

```
uint nv::FloatImage::indexMirror(int x,int y) const
```

AST · строки 240–257

```
242 Если (m_width == 1)
242   Записывает в x значение 0
244 Записывает в x значение abs(x)
245 Цикл с условием — while (x >= m_width)
246   Записывает в x значение abs(m_width + m_width - x - 2)
249 Если (m_height == 1)
249   Записывает в y значение 0
251 Записывает в y значение abs(y)
252 Цикл с условием — while (y >= m_height)
253   Записывает в y значение abs(m_height + m_height - y - 2)
256 Возвращает index(x, y)
```

<a id="sym-2089981"></a>

## nv::FloatImage::index

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/FloatImage.h, строка 259 · function

```
uint nv::FloatImage::index(int x,int y,WrapMode wm) const
```

AST · строки 259–264

```
261 Если (wm == WrapMode_Clamp)
261   Возвращает indexClamp(x, y)
262 Если (wm == WrapMode_Repeat)
262   Возвращает indexRepeat(x, y)
263 Возвращает indexMirror(x, y)
```

<a id="sym-2089982"></a>

## nv::BitMap::BitMap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 17 · function

```
nv::BitMap::BitMap(uint w,uint h)
```

AST · строки 17–20

```
17 Инициализирует — : m_width(w), m_height(h), m_bitArray(w*h)
19 Пустое тело функции.
```

<a id="sym-2089983"></a>

## nv::BitMap::width

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 22 · function

```
const uint nv::BitMap::width() const
```

AST · строки 22–22

```
22 Возвращает m_width
```

<a id="sym-2089984"></a>

## nv::BitMap::height

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 23 · function

```
const uint nv::BitMap::height() const
```

AST · строки 23–23

```
23 Возвращает m_height
```

<a id="sym-2089985"></a>

## nv::BitMap::bitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 25 · function

```
bool nv::BitMap::bitAt(uint x,uint y) const
```

AST · строки 25–29

```
27 Вызывает nvDebugCheck(x < m_width && y < m_height)
28 Возвращает m_bitArray.bitAt(y * m_width + x)
```

<a id="sym-2089986"></a>

## nv::BitMap::bitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 30 · function

```
bool nv::BitMap::bitAt(uint idx) const
```

Возвращает результат m_bitArray.bitAt с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает m_bitArray.bitAt(idx)
```

<a id="sym-2089987"></a>

## nv::BitMap::setBitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 35 · function

```
void nv::BitMap::setBitAt(uint x,uint y)
```

AST · строки 35–39

```
37 Вызывает nvDebugCheck(x < m_width && y < m_height)
38 Вызывает m_bitArray.setBitAt(y * m_width + x)
```

<a id="sym-2089988"></a>

## nv::BitMap::setBitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 40 · function

```
void nv::BitMap::setBitAt(uint idx)
```

Передаёт управление m_bitArray.setBitAt с аргументами idx. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает m_bitArray.setBitAt(idx)
```

<a id="sym-2089989"></a>

## nv::BitMap::clearBitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 45 · function

```
void nv::BitMap::clearBitAt(uint x,uint y)
```

AST · строки 45–49

```
47 Вызывает nvDebugCheck(x < m_width && y < m_height)
48 Вызывает m_bitArray.clearBitAt(y * m_width + x)
```

<a id="sym-2089990"></a>

## nv::BitMap::clearBitAt

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 50 · function

```
void nv::BitMap::clearBitAt(uint idx)
```

Передаёт управление m_bitArray.clearBitAt с аргументами idx. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает m_bitArray.clearBitAt(idx)
```

<a id="sym-2089991"></a>

## nv::BitMap::clearAll

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 55 · function

```
void nv::BitMap::clearAll()
```

Передаёт управление m_bitArray.clearAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает m_bitArray.clearAll()
```

<a id="sym-2089992"></a>

## nv::BitMap::setAll

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 60 · function

```
void nv::BitMap::setAll()
```

Передаёт управление m_bitArray.setAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает m_bitArray.setAll()
```

<a id="sym-2089993"></a>

## nv::BitMap::toggleAll

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 65 · function

```
void nv::BitMap::toggleAll()
```

Передаёт управление m_bitArray.toggleAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает m_bitArray.toggleAll()
```

<a id="sym-2089994"></a>

## nv::swap

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 70 · function

```
void nv::swap(BitMap & a,BitMap & b)
```

AST · строки 70–77

```
72 Вызывает nvCheck(a.m_width == b.m_width)
73 Вызывает nvCheck(a.m_height == b.m_height)
76 Вызывает swap(a.m_bitArray, b.m_bitArray)
```

<a id="sym-2089995"></a>

## nv::fillVoronoi

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 87 · prototype

```
NVIMAGE_API void nv::fillVoronoi(FloatImage * img,const BitMap * bmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089996"></a>

## nv::fillBlur

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 88 · prototype

```
NVIMAGE_API void nv::fillBlur(FloatImage * img,const BitMap * bmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089997"></a>

## nv::fillPullPush

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 89 · prototype

```
NVIMAGE_API void nv::fillPullPush(FloatImage * img,const BitMap * bmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089998"></a>

## nv::fillExtrapolate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 91 · prototype

```
NVIMAGE_API void nv::fillExtrapolate(int passCount,FloatImage * img,BitMap * bmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2089999"></a>

## nv::fillQuadraticExtrapolate

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/HoleFilling.h, строка 92 · prototype

```
NVIMAGE_API void nv::fillQuadraticExtrapolate(int passCount,FloatImage * img,BitMap * bmap,int coverageIndex=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2090000"></a>

## nv::Image::Image

Source/ThirdParty/nvTextureTools/nvTextureTools-2.0.8/src/src/nvimage/Image.h, строка 24 · prototype

```
nv::Image::Image()
```

Реализация для этой записи пока не установлена.

