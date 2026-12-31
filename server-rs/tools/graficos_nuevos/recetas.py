from recolor import ramp
AZUL=ramp('0b1030','16205a','22348c','3550b8','5a7ad8','9ab4f0')
CAOS=ramp('0e0606','1e0a0a','341010','561616','8a1c1c','c03030')
NARANJA=ramp('2a1204','4e2206','80380a','b05410','d8781c','f0a850')
NARANJA_OSC=ramp('1e0a04','3a1406','5e220a','8a3410','b44c18','d86c28')
ORO=ramp('3a2606','6a4a0c','a07818','d0a828','f0d050','fff0a0')
PLATA=ramp('1a1c22','3a3e48','666c78','9aa0aa','c8ccd4','f0f2f6')
ACERO=ramp('101216','22262e','363c48','525a68','767e8c')
CUERO_NEGRO=(ramp('0c0c0e','18161a','242228','34323a','4a4a54','8a909c'),1.4)
MARRON_OSC=ramp('140a04','28160a','3e2410','58361a')
VIOLETA=ramp('160a22','2c1240','46206a','663494','8a52bc','b084e0')
INDIGO=ramp('0a0c26','141a48','202c70','2e409a','4a5cc0','7c8ee0','b0bcf0')
INDIGO_T=ramp('0a0c26','141a48','202c70','2e409a','3a4eb0','4a5cc0','6a7cd8')
OXIDO=ramp('1e0604','3a0c06','5e160a','8a2210','b4361a','d85028')
ORO_PALIDO=ramp('2a2010','4a3c22','7a6838','b09a50','d8c070','f8eaa8')
PLATA_ORO=ramp('1c1a14','3e3a2c','6c6448','a09668','d0c690','f6f0c8')
NEGRO_ROJO=ramp('0c0808','1c1414','2c2020')
# id, nombre, cuerpo base, reglas, objetos, ícono base (grh), apéndice
CUERPOS=[
 ('armada_liv1','Armadura de Asesino Imperial 1ª',48,{'gris':AZUL,'azul':ACERO,'amarillo':PLATA},[1550],680,'C14'),
 ('armada_liv1_b','Armadura de Asesino Imperial 1ª (Bajos)',430,{'gris':AZUL,'azul':ACERO,'amarillo':PLATA},[1551],680,'C14'),
 ('armada_liv2','Armadura de Asesino Imperial 2ª',48,{'gris':AZUL,'azul':ACERO,'amarillo':ORO},[1572],680,'C14'),
 ('armada_liv2_b','Armadura de Asesino Imperial 2ª (Bajos)',430,{'gris':AZUL,'azul':ACERO,'amarillo':ORO},[1573],680,'C14'),
 ('caos_liv1','Armadura de Asesino del Caos 1ª',48,{'gris':CAOS,'azul':NEGRO_ROJO,'amarillo':PLATA},[1506],680,'C14'),
 ('caos_liv1_b','Armadura de Asesino del Caos 1ª (Bajos)',430,{'gris':CAOS,'azul':NEGRO_ROJO,'amarillo':PLATA},[1507],680,'C14'),
 ('caos_liv2','Armadura de Asesino del Caos 2ª',48,{'gris':CAOS,'azul':NEGRO_ROJO,'amarillo':ORO},[1528],680,'C14'),
 ('caos_liv2_b','Armadura de Asesino del Caos 2ª (Bajos)',430,{'gris':CAOS,'azul':NEGRO_ROJO,'amarillo':ORO},[1529],680,'C14'),
 ('milicia_liv1','Armadura de Asesino Miliciano 1ª',48,{'gris':NARANJA,'azul':MARRON_OSC,'amarillo':PLATA},[1599],680,'C14'),
 ('milicia_liv1_b','Armadura de Asesino Miliciano 1ª (Bajos)',430,{'gris':NARANJA,'azul':MARRON_OSC,'amarillo':PLATA},[1600],680,'C14'),
 ('milicia_liv2','Armadura de Asesino Miliciano 2ª',48,{'gris':NARANJA,'azul':MARRON_OSC,'amarillo':ORO},[1601],680,'C14'),
 ('milicia_liv2_b','Armadura de Asesino Miliciano 2ª (Bajos)',430,{'gris':NARANJA,'azul':MARRON_OSC,'amarillo':ORO},[1602],680,'C14'),
 ('milicia_pes1','Vestimentas de Miliciano 1ª (placas)',64,{'azul':NARANJA,'rojo':MARRON_OSC,'amarillo':ORO},[1588],690,'C12'),
 ('milicia_pes1_b','Vestimentas de Miliciano 1ª (placas, Bajos)',102,{'azul':NARANJA,'rojo':MARRON_OSC,'amarillo':ORO},[1589],768,'C12'),
 ('milicia_pes2','Armadura de Guerrero Miliciano 2ª',169,{'gris':ORO_PALIDO,'azul':NARANJA,'rojo':NARANJA_OSC,'amarillo':PLATA},[1590],870,'C12/C13'),
 ('milicia_pes2_b','Armadura de Guerrero Miliciano 2ª (Bajos)',102,{'gris':ORO_PALIDO,'azul':NARANJA,'rojo':NARANJA_OSC,'amarillo':PLATA},[1591],5340,'C12/C13'),
 ('milicia_tun2','Túnica de Hechicero Miliciano 2ª',217,{'marron':OXIDO,'amarillo':OXIDO,'piel':OXIDO,'gris':ORO},[1592],31201,'C13'),
 ('milicia_tun2_b','Túnica de Hechicero Miliciano 2ª (Bajos)',216,{'marron':OXIDO,'amarillo':OXIDO,'piel':OXIDO,'gris':ORO},[1593],31202,'C13'),
 ('armada_pes2_b','Armadura Imperial de 2ª, placas (Bajos)',102,{'gris':PLATA,'azul':AZUL,'rojo':ORO},[1571,1579,1581,1583],5340,'C15'),
 ('sacro_liv2','Armadura de Cuero Sacra (Sacro II)',281,{'gris':CUERO_NEGRO},[],17509,'C2'),
 ('sacro_liv2_b','Armadura de Cuero Sacra (Sacro II, Bajos)',430,{'gris':CUERO_NEGRO,'azul':ACERO,'amarillo':PLATA},[],17509,'C2'),
 ('sacro_liv4','Armadura de Cuero de Dragón Sacra (Sacro IV)',281,{'gris':VIOLETA,'marron':ORO,'amarillo':ORO},[],17509,'C3'),
 ('sacro_liv4_b','Armadura de Cuero de Dragón Sacra (Sacro IV, Bajos)',430,{'gris':VIOLETA,'azul':NEGRO_ROJO,'amarillo':ORO},[],17509,'C3'),
 ('sacro_tun3','Túnica Sacra III (rúnica)',269,{'gris':INDIGO_T,'rojo':ORO,'marron':ORO},[],1011,'C4'),
 ('sacro_tun3_b','Túnica Sacra III (rúnica, Bajos)',305,{'verde':INDIGO,'azul':INDIGO,'gris':ORO,'amarillo':ORO},[],19446,'C4/C9'),
 ('placas1_b','Armadura de Placas Completa +1 (Bajos)',54,{'gris':PLATA,'azul':ACERO},[392],659,'Sacro I'),
 ('placas2_b','Armadura de Placas Completa +2 (Bajos)',54,{'gris':PLATA_ORO,'azul':ORO},[393],659,'Sacro I'),
]
