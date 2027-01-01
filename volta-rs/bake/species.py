#!/usr/bin/env python3
"""The real species of the trees in Barcelona's parks and green zones, for src/flora.rs: writes volta-rs/data/species.bin.

Source: "Arbrat de zona" and "Arbrat dels parcs", Open Data BCN, Ajuntament de Barcelona, CC BY 4.0
https://opendata-ajuntament.barcelona.cat/data/dataset/arbrat-zona and .../arbrat-parcs

python3 volta-rs/bake/species.py [folder]    with a folder, the answers are kept there and read again the next time

The file: a line with the names of the models, separated by spaces; then 5 bytes a tree: x and z as i16 in quarters of a metre, and the number of its model.
"""
import json, math, os, struct, sys, urllib.request
API = 'https://opendata-ajuntament.barcelona.cat/data/api/3/action/datastore_search'
SETS = {'zona': '29cd5c1f-11b1-404b-b3a5-ae29940b8c55', 'parcs': '23076aaa-4f0e-4045-b4e5-61d5e651b5a6'}
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'data', 'species.bin')
# A species, or else its genus, to the model that looks most like it.
LOOKS = {k.strip(): v for v, l in {
    'plane_tree/0': 'Platanus', 'nettle_tree/0': 'Celtis, Zelkova, Ostrya, Carpinus, Corylus, Alnus', 'tipuana/0': 'Tipuana', 'pagoda_tree/0': 'Styphnolobium', 'lime_tree/0': 'Tilia',
    'stone_pine/0': 'Pinus pinea', 'aleppo_pine/0': 'Pinus', 'cedar/0': 'Cedrus, Abies, Picea, Araucaria, Sequoia, Sequoiadendron, Cryptomeria, Taxodium, Podocarpus', 'cypress/0': 'Cupressus, Platycladus, Hesperocyparis, X, Thuja, Calocedrus, Juniperus, Tetraclinis, Chamaecyparis, Taxus',
    'jacaranda/0': 'Jacaranda, Paulownia', 'poplar/0': 'Populus', 'holm_oak/0': 'Quercus ilex, Quercus suber, Quercus rotundifolia, Quercus coccifera, Phillyrea', 'wood_oak/0': 'Quercus, Castanea', 'elm/0': 'Ulmus', 'olive_tree/0': 'Olea, Elaeagnus',
    'orange_tree/0': 'Citrus', 'cherry_plum/0': 'Prunus', 'almond/0': 'Prunus amygdalus, Prunus dulcis', 'pear_tree/0': 'Pyrus, Malus, Crataegus, Prunus avium, Prunus serrulata, Cydonia, Sambucus', 'arbutus/0': 'Arbutus, Rhamnus, Pistacia lentiscus, Myrtus, Callistemon',
    'robinia/0': 'Robinia', 'honey_locust/0': 'Gleditsia, Parkinsonia', 'melia/0': 'Melia', 'koelreuteria/0': 'Koelreuteria', 'privet_tree/0': 'Ligustrum, Photinia, Stranvaesia, Viburnum', 'bottle_tree/0': 'Brachychiton', 'judas_tree/0': 'Cercis', 'silk_floss/0': 'Ceiba, Bauhinia, Handroanthus, Tabebuia',
    'coral_tree/0': 'Erythrina, Brachychiton acerifolius', 'pomegranate/0': 'Punica', 'crape_myrtle/0': 'Lagerstroemia, Hibiscus, Vitex', 'ginkgo/0': 'Ginkgo, Liriodendron', 'magnolia/0': 'Magnolia', 'mimosa/0': 'Acacia, Vachellia', 'rubber_tree/0': 'Ficus, Harpephyllum, Ekebergia, Persea', 'fig_tree/0': 'Ficus carica',
    'eucalyptus/0': 'Eucalyptus, Corymbia', 'pepper_tree/0': 'Schinus', 'box_elder/0': 'Acer negundo', 'maple/0': 'Acer', 'tamarisk/0': 'Tamarix', 'grevillea/0': 'Grevillea', 'albizia/0': 'Albizia, Delonix, Leucaena',
    'mulberry/0': 'Morus, Broussonetia, Maclura, Diospyros, Ziziphus', 'carob/0': 'Ceratonia', 'laurel/0': 'Laurus, Cinnamomum, Cocculus, Pittosporum, Eugenia, Metrosideros', 'casuarina/0': 'Casuarina', 'ombu/0': 'Phytolacca', 'ash/0': 'Fraxinus, Ailanthus, Juglans, Pterocarya, Cormus, Pistacia, Rhus, Carya, Toona',
    'horse_chestnut/0': 'Aesculus', 'sweetgum/0': 'Liquidambar, Quercus rubra, Parrotia', 'loquat/0': 'Eriobotrya', 'lagunaria/0': 'Lagunaria', 'catalpa/0': 'Catalpa, Firmiana', 'weeping_willow/0': 'Salix',
    'palm/0': 'Phoenix dactylifera, Syagrus, Archontophoenix, Howea, Roystonea', 'palm/2': 'Trachycarpus, Livistona, Sabal', 'canary_palm/0': 'Phoenix', 'canary_palm/1': 'Butia', 'small_palm/0': 'Chamaerops, Brahea, Trithrinax', 'small_palm/2': 'Yucca, Cordyline, Dracaena', 'small_palm/1': 'Cycas',
    'palm/1': 'Washingtonia',
}.items() for k in l.split(',')}


def rows(name, keep):
    f = keep and os.path.join(keep, name + '.json')
    if f and os.path.exists(f): return json.load(open(f))
    got = []
    while True:
        with urllib.request.urlopen(f'{API}?resource_id={SETS[name]}&limit=10000&offset={len(got)}', timeout=90) as a: r = json.load(a)['result']
        got += r['records']
        if not r['records'] or len(got) >= r['total']: break
    if f: json.dump(got, open(f, 'w'))
    return got


def look(latin):
    w = latin.replace('×', ' ').split()
    return LOOKS.get(' '.join(w[:2])) or LOOKS.get(w[0]) if w else None


def main():
    keep = sys.argv[1] if len(sys.argv) > 1 else None; names = sorted(set(LOOKS.values())); trees, lost = {}, {}
    for s in SETS:
        for r in rows(s, keep):
            m = look(r['cat_nom_cientific'] or ''); x, z = (float(r['longitud']) - 2.17) * 83641, (41.387 - float(r['latitud'])) * 111061
            if m is None: lost[r['cat_nom_cientific']] = lost.get(r['cat_nom_cientific'], 0) + 1; continue
            k = (math.floor(x * 4 + .5), math.floor(z * 4 + .5))
            if all(-32768 <= v < 32768 for v in k): trees[k] = names.index(m)
    with open(OUT, 'wb') as o: o.write((' '.join(names) + '\n').encode()); o.write(b''.join(struct.pack('<hhB', *k, m) for k, m in sorted(trees.items())))
    print(len(trees), 'trees of', len(names), 'kinds;', sum(lost.values()), 'left to the rules:', sorted(lost.items(), key=lambda l: -l[1])[:12])


if __name__ == '__main__': main()
