use std::collections::HashMap;

// Estrutura do Produto para a MegaStore
#[derive(Debug, Clone)]
struct Produto {
    id: u32,
    nome: String,
    marca: String,
    categoria: String,
}

fn main() {
    // Tabela Hash: Chave = Categoria | Valor = Lista de Produtos
    // Isso resolve o problema de lentidão (Busca em O(1))
    let mut tabela_hash: HashMap<String, Vec<Produto>> = HashMap::new();

    // Populando o catálogo
    let itens = vec![
        Produto { id: 1, nome: "TV 4K".into(), marca: "Samsung".into(), categoria: "Eletronicos".into() },
        Produto { id: 2, nome: "iPhone 15".into(), marca: "Apple".into(), categoria: "Eletronicos".into() },
        Produto { id: 3, nome: "Geladeira".into(), marca: "Brastemp".into(), categoria: "Eletrodomesticos".into() },
    ];

    // Indexando os produtos na Tabela Hash
    for p in itens {
        tabela_hash.entry(p.categoria.clone()).or_insert(Vec::new()).push(p);
    }

    println!("=== MegaStore: Busca Otimizada com Tabelas Hash ===");
    
    // Teste de busca
    let busca = "Eletronicos";
    if let Some(resultados) = tabela_hash.get(busca) {
        println!("\nProdutos em '{}':", busca);
        for prod in resultados {
            println!("- {} (Marca: {})", prod.nome, prod.marca);
        }
    }
}