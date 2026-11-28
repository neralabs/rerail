//! The classes, by shape key: written by `join-lab classes` from the captures' labels (each run's shape and its
//! stage records' forms), merged with those it held. Not edited by hand: each form is a stage's parts
//! (`stage::<f_<form>::M>(f_<form>::run)`, its type and root), each class its shape's key, name and forms.

#[allow(unused_imports)]
use super::{Bufs, Class, Job, St, StageClass, stage};

pub const CLASSES: &[Class] = &[
    Class { key: 0x05abfdf41f8768fe, name: "s-05abfdf41f8768fe", stages: &[&F_0100000400000000] },
    Class { key: 0x078175d25c73ebf2, name: "s-078175d25c73ebf2", stages: &[&F_0100000400002210, &F_0100000800000000] },
    Class { key: 0x0881a58591ab27c3, name: "s-0881a58591ab27c3", stages: &[&F_0100000000002212, &F_0100000400000000] },
    Class { key: 0x0aef56a1aea83491, name: "s-0aef56a1aea83491", stages: &[&F_0100000400000000, &F_010040000000000a] },
    Class { key: 0x103252e143a6a0b2, name: "s-103252e143a6a0b2", stages: &[&F_0100000c00000000, &F_0100400000402214] },
    Class { key: 0x111cf6137821f7fc, name: "s-111cf6137821f7fc", stages: &[&F_0100000000002212, &F_0100000400000000] },
    Class { key: 0x112ccb9bc5c707df, name: "s-112ccb9bc5c707df", stages: &[&F_0100000c00000000] },
    Class { key: 0x1159c8c0ba5b927d, name: "s-1159c8c0ba5b927d", stages: &[&F_0100000400002490, &F_0100000400402210, &F_010040000000000a, &F_0100608008000003, &F_0100608408000290, &F_0100610418002490, &F_01008000000024a1] },
    Class { key: 0x1411f051a3d430b0, name: "s-1411f051a3d430b0", stages: &[&F_0100000400002210, &F_0100000800000290, &F_0100000800402210, &F_0100400400000000, &F_01008000000064a1, &F_01008004000064a0] },
    Class { key: 0x1491d82f6303627f, name: "s-1491d82f6303627f", stages: &[&F_0100000800000000] },
    Class { key: 0x158e120a1fce3671, name: "s-158e120a1fce3671", stages: &[&F_0100000000002211, &F_0100000800000000] },
    Class { key: 0x18ad992c5a56fb87, name: "s-18ad992c5a56fb87", stages: &[&F_0100000400002210, &F_0100400000000007, &F_010040000000000a, &F_0100608008000003, &F_0100608408000290, &F_0100608408002210, &F_0100608408002290, &F_01008000000024a1, &F_01008004000024a0, &F_0100e084080024b0] },
    Class { key: 0x1f69df2134bd8c5b, name: "s-1f69df2134bd8c5b", stages: &[&F_0100000400000000] },
    Class { key: 0x1f8863c2e25795b5, name: "s-1f8863c2e25795b5", stages: &[&F_0100000400002210, &F_0100000800000000, &F_0100400000000007, &F_010040000000000a, &F_0100608408002290, &F_0100610818000000, &F_01008000000024a1, &F_01008000000024b2, &F_0100e084080024b0] },
    Class { key: 0x200728769d5bc9b8, name: "s-200728769d5bc9b8", stages: &[&F_0100000400000000, &F_0100400000002214] },
    Class { key: 0x22db7ff8c5f6698c, name: "s-22db7ff8c5f6698c", stages: &[&F_0100000400000000] },
    Class { key: 0x258a0c344175bcf0, name: "s-258a0c344175bcf0", stages: &[&F_0100000400002210, &F_0100000800000000] },
    Class { key: 0x27830ebb9e794203, name: "s-27830ebb9e794203", stages: &[&F_0100000000002211, &F_0100000800000000] },
    Class { key: 0x28c54b9d365aab6f, name: "s-28c54b9d365aab6f", stages: &[&F_0100000000006491, &F_0100000400002290, &F_0100000800000080, &F_010040000000000a, &F_0100400400000000, &F_01008008000022a0] },
    Class { key: 0x2a88e358b9521812, name: "s-2a88e358b9521812", stages: &[&F_0100000400000000, &F_0100000800002210] },
    Class { key: 0x2b89c429668cb69e, name: "s-2b89c429668cb69e", stages: &[&F_0100000c00000000, &F_010040000000000a] },
    Class { key: 0x312d0e7e133374cd, name: "s-312d0e7e133374cd", stages: &[&F_0100000400002490, &F_010040000000000a, &F_0100608008000003, &F_0100608408000290, &F_0100608408002490, &F_01008000000024a1] },
    Class { key: 0x313a46a45953729a, name: "s-313a46a45953729a", stages: &[&F_0100000400002210, &F_0100000400006410, &F_0100000800000000] },
    Class { key: 0x32f3a9ba422ec12a, name: "s-32f3a9ba422ec12a", stages: &[&F_0100000400000210] },
    Class { key: 0x34e79c2c951d7bac, name: "s-34e79c2c951d7bac", stages: &[&F_0100000400000000] },
    Class { key: 0x35fcdfd0953f08ea, name: "s-35fcdfd0953f08ea", stages: &[&F_0100608808000210] },
    Class { key: 0x36f2694988d61ded, name: "s-36f2694988d61ded", stages: &[&F_0100000400000000, &F_010040000000221a] },
    Class { key: 0x38544341ffe718f2, name: "s-38544341ffe718f2", stages: &[&F_0100000000002211, &F_0100000000002212, &F_0100000400000000] },
    Class { key: 0x3a56b6c9a85f0bd1, name: "s-3a56b6c9a85f0bd1", stages: &[&F_0100000000002211, &F_0100000000004411, &F_0100000400000000, &F_0100000400006410, &F_0100000800002210, &F_0100400000000007, &F_010040000000000a, &F_0100400400000000, &F_0100608408006410] },
    Class { key: 0x3a9f1d35221879f3, name: "s-3a9f1d35221879f3", stages: &[&F_0100000400402210, &F_0100100800000000] },
    Class { key: 0x3b1dfa1126dc106e, name: "s-3b1dfa1126dc106e", stages: &[&F_0100000000002212, &F_0100000000402212, &F_0100000400402210, &F_010000040040a610, &F_0100000800402210, &F_0100000c00000000, &F_0100400000000006, &F_0100400000000007, &F_010040000000000a] },
    Class { key: 0x402d6b6aa2f8e9c8, name: "s-402d6b6aa2f8e9c8", stages: &[&F_0100000400000290, &F_0100000400002210, &F_0100000400002490, &F_0100000800402210, &F_01008004000064a0] },
    Class { key: 0x406777f9c7b80e5f, name: "s-406777f9c7b80e5f", stages: &[&F_0100000400000000] },
    Class { key: 0x43a8ea461cbcffa5, name: "s-43a8ea461cbcffa5", stages: &[&F_010000000001e811, &F_010000000001e812, &F_0100000400000000, &F_0100001000002210] },
    Class { key: 0x45544bee29625687, name: "s-45544bee29625687", stages: &[&F_0100000800000000, &F_0100400000002214] },
    Class { key: 0x45643a4c6405154c, name: "s-45643a4c6405154c", stages: &[&F_0100000400000000, &F_010040000000221a] },
    Class { key: 0x4982518ef96476f9, name: "s-4982518ef96476f9", stages: &[&F_0100000000402411, &F_0100000400402210, &F_0100100400000000] },
    Class { key: 0x4a7a8a7e9b5241a7, name: "s-4a7a8a7e9b5241a7", stages: &[&F_0100000800000290, &F_0100000800402210, &F_010040000000000a, &F_0100400400000000, &F_01008000000064a1] },
    Class { key: 0x4c691ef90440a2d1, name: "s-4c691ef90440a2d1", stages: &[&F_0100000000002212, &F_0100000400000000] },
    Class { key: 0x4c9d4fe28f55e02b, name: "s-4c9d4fe28f55e02b", stages: &[&F_0100000800000290, &F_0100400400000000, &F_01008000000022a1, &F_01008000000022ab, &F_01008000000064a1] },
    Class { key: 0x4dfc35fb23f5b172, name: "s-4dfc35fb23f5b172", stages: &[&F_010040000000000a, &F_0100608408000290, &F_0100608408002490, &F_01008000000024a1] },
    Class { key: 0x4ef5c858dfde36c9, name: "s-4ef5c858dfde36c9", stages: &[&F_0100000400000000] },
    Class { key: 0x52d5c877d2d3796d, name: "s-52d5c877d2d3796d", stages: &[&F_0100000400002210, &F_0100000800000000] },
    Class { key: 0x5679f09ae567a3a5, name: "s-5679f09ae567a3a5", stages: &[&F_0100000400006410, &F_0100000c00000000] },
    Class { key: 0x570dda21dab40bf9, name: "s-570dda21dab40bf9", stages: &[&F_0100000000002211, &F_0100000400000210] },
    Class { key: 0x5845fbc30c50e518, name: "s-5845fbc30c50e518", stages: &[&F_0100000c00000000] },
    Class { key: 0x594c9483ba4b9f1f, name: "s-594c9483ba4b9f1f", stages: &[&F_0100000000002211, &F_010000000040221b, &F_0100000800000290, &F_0100400400000000, &F_01008000000064a1] },
    Class { key: 0x5fcaa27aa961eda0, name: "s-5fcaa27aa961eda0", stages: &[&F_0100000400000000, &F_0100000400002210] },
    Class { key: 0x61c6b93d21dfabeb, name: "s-61c6b93d21dfabeb", stages: &[&F_0100000400402210, &F_010040000000000a, &F_0100608408002490, &F_0100610418000290, &F_01008000000024a1] },
    Class { key: 0x634ea64cd7e1cd21, name: "s-634ea64cd7e1cd21", stages: &[&F_0100000800000000, &F_0100408400000003, &F_0100608008000003] },
    Class { key: 0x63fca32c0252851e, name: "s-63fca32c0252851e", stages: &[&F_0100000000002211, &F_0100000400000000, &F_0100000400002290] },
    Class { key: 0x648762e8af7b1444, name: "s-648762e8af7b1444", stages: &[&F_0100000000002212, &F_0100000800000000, &F_0100610418002210] },
    Class { key: 0x64b41ef6c037b8fb, name: "s-64b41ef6c037b8fb", stages: &[&F_0100000800000290, &F_0100000800402210, &F_010040000000000a, &F_0100400400000000, &F_01008000000064a1] },
    Class { key: 0x66d6e65236d6fef0, name: "s-66d6e65236d6fef0", stages: &[&F_0100000400402210, &F_0100100400000000] },
    Class { key: 0x6a19b75f8b4632b0, name: "s-6a19b75f8b4632b0", stages: &[&F_0100000400000000, &F_010040000000000a, &F_010040000000221a] },
    Class { key: 0x6d71c1e4c39a093d, name: "s-6d71c1e4c39a093d", stages: &[&F_0100000400002490, &F_010040000000000a, &F_0100608008000003, &F_0100608408000290, &F_0100608408002490, &F_01008000000024a1] },
    Class { key: 0x6e896079f474ead2, name: "s-6e896079f474ead2", stages: &[&F_0100000400000000, &F_0100000400402210] },
    Class { key: 0x6ed558f8152c646d, name: "s-6ed558f8152c646d", stages: &[&F_0100000400000000, &F_010040000000221a] },
    Class { key: 0x70781fc3ce8e79c5, name: "s-70781fc3ce8e79c5", stages: &[&F_0100000000000002, &F_0100001000000000] },
    Class { key: 0x70fcf10a79eaf662, name: "s-70fcf10a79eaf662", stages: &[&F_0100000400000000, &F_0100000800002210] },
    Class { key: 0x711a95bdd88da4c4, name: "s-711a95bdd88da4c4", stages: &[&F_0100000400000000, &F_0100400000000004] },
    Class { key: 0x785e04afd73bc944, name: "s-785e04afd73bc944", stages: &[&F_0100000400000000, &F_010000040000e810, &F_0100000800002210, &F_0100400000006414] },
    Class { key: 0x7b141cbbc4fb2c6c, name: "s-7b141cbbc4fb2c6c", stages: &[&F_0100000400000000, &F_010040000000221a] },
    Class { key: 0x7b1ab46d68b56871, name: "s-7b1ab46d68b56871", stages: &[&F_0100000800000000, &F_0100400000000007, &F_010040000000000a, &F_010040000000221a] },
    Class { key: 0x7e705b80d230adf7, name: "s-7e705b80d230adf7", stages: &[&F_0100000400000000, &F_0100000400002210] },
    Class { key: 0x8001edc9429e0f1e, name: "s-8001edc9429e0f1e", stages: &[&F_0100000400000000, &F_010040000000221a] },
    Class { key: 0x85a8e020e904f7f8, name: "s-85a8e020e904f7f8", stages: &[&F_0100000400000290, &F_0100000400002490, &F_0100000800402210, &F_0100400000000007] },
    Class { key: 0x85da41eff442e474, name: "s-85da41eff442e474", stages: &[&F_0100000400000000, &F_0100001000002210] },
    Class { key: 0x89f2e822a97acef6, name: "s-89f2e822a97acef6", stages: &[&F_0100000c00000000, &F_0100608408006410] },
    Class { key: 0x8b24b4a5b32d34c8, name: "s-8b24b4a5b32d34c8", stages: &[&F_0100000800000210] },
    Class { key: 0x8b3a16b885c0a435, name: "s-8b3a16b885c0a435", stages: &[&F_0100000400000000, &F_0100000400002210, &F_0100400000000007, &F_010040000000000a] },
    Class { key: 0x8b93a2d66019ff77, name: "s-8b93a2d66019ff77", stages: &[&F_0100000000002211, &F_0100000400002210, &F_0100000800000000] },
    Class { key: 0x8c5cc1be716f2032, name: "s-8c5cc1be716f2032", stages: &[&F_0100000400000000, &F_0100000400002210] },
    Class { key: 0x8caaba0247eba48a, name: "s-8caaba0247eba48a", stages: &[&F_0100000400402210, &F_0100100800000000, &F_0100608408402210] },
    Class { key: 0x8fd87d4b909d0f41, name: "s-8fd87d4b909d0f41", stages: &[&F_010040000000000a, &F_0100610818000290, &F_01008000000024a1] },
    Class { key: 0x92f6d0d9af3a8c94, name: "s-92f6d0d9af3a8c94", stages: &[&F_0100000400000000] },
    Class { key: 0x96537fa1e011e408, name: "s-96537fa1e011e408", stages: &[&F_0100000800000000, &F_0100000800002210, &F_0100608408006410] },
    Class { key: 0x976c85f95d763c62, name: "s-976c85f95d763c62", stages: &[&F_0100000000002411, &F_0100000400000000] },
    Class { key: 0x9ab501a5af9300ea, name: "s-9ab501a5af9300ea", stages: &[&F_0100000400002210, &F_0100000c00000000, &F_0100608408006410] },
    Class { key: 0x9beb2f4db7347fcb, name: "s-9beb2f4db7347fcb", stages: &[&F_0100000400000000, &F_0100000800000000, &F_0100400000000007, &F_010040000000000a] },
    Class { key: 0x9e334029caf6f0ac, name: "s-9e334029caf6f0ac", stages: &[&F_0100000000002211, &F_0100000800000000, &F_0100400800000000, &F_0100608008000003] },
    Class { key: 0x9ebabe2a5f28123b, name: "s-9ebabe2a5f28123b", stages: &[&F_0100000800000210] },
    Class { key: 0xa5b2b7562c8a833d, name: "s-a5b2b7562c8a833d", stages: &[&F_0100000000002211, &F_010000000040221b, &F_0100000400000290, &F_0100000400002490] },
    Class { key: 0xaabf25cdf0c3fe10, name: "s-aabf25cdf0c3fe10", stages: &[&F_0100000400000000, &F_010040000000000a, &F_010040000000221a] },
    Class { key: 0xac7438e92ac5c0fe, name: "s-ac7438e92ac5c0fe", stages: &[&F_0100000400000000, &F_0100400000000006] },
    Class { key: 0xafd9c49f2734f4d0, name: "s-afd9c49f2734f4d0", stages: &[&F_0100000000002211, &F_0100000400002210, &F_0100000400006410, &F_0100000800000000, &F_0100400000000007, &F_010040000000000a] },
    Class { key: 0xb33fa484b172348f, name: "s-b33fa484b172348f", stages: &[&F_0100000000002211, &F_0100000400002210, &F_0100000400006410, &F_0100000800000000, &F_0100400000000007, &F_010040000000000a] },
    Class { key: 0xb4ba86818f4fb83b, name: "s-b4ba86818f4fb83b", stages: &[&F_010000000000e611, &F_0100000400002210, &F_0100000c00000000] },
    Class { key: 0xb63941acbf4c784e, name: "s-b63941acbf4c784e", stages: &[&F_0100000000002211, &F_0100000400000210] },
    Class { key: 0xb82263d4742bbdaf, name: "s-b82263d4742bbdaf", stages: &[&F_0100000000002211, &F_0100000400000000] },
    Class { key: 0xb97189e7325a002b, name: "s-b97189e7325a002b", stages: &[&F_0100000400000290, &F_0100000400002490, &F_0100000800402210, &F_010040000000000a] },
    Class { key: 0xb9fad1e884dcd800, name: "s-b9fad1e884dcd800", stages: &[&F_0100000800000000, &F_010040000000000a, &F_0100610018000003] },
    Class { key: 0xba7ecebb0e9a9bd3, name: "s-ba7ecebb0e9a9bd3", stages: &[&F_0100001000000000] },
    Class { key: 0xbb67cc5b6579ce42, name: "s-bb67cc5b6579ce42", stages: &[&F_0100400000000007, &F_010040000000000a, &F_010040000000221a, &F_0100609008000000] },
    Class { key: 0xbd22ed71521a7392, name: "s-bd22ed71521a7392", stages: &[&F_0100000400002210, &F_0100400000000007, &F_010040000000000a, &F_0100608008000003, &F_0100608408000290, &F_0100608408002210, &F_0100608408002290, &F_01008000000024b2, &F_01008004000024a0] },
    Class { key: 0xbdb2860ca1f663e0, name: "s-bdb2860ca1f663e0", stages: &[&F_010000000000e612, &F_0100000c00000000] },
    Class { key: 0xbecc2a4158e43e3d, name: "s-becc2a4158e43e3d", stages: &[&F_0100000400002210, &F_0100000800000000, &F_0100001000002210] },
    Class { key: 0xbff0f9d7a13c82be, name: "s-bff0f9d7a13c82be", stages: &[&F_0100000000002211, &F_0100000400000000] },
    Class { key: 0xc04f9565b6d25df5, name: "s-c04f9565b6d25df5", stages: &[&F_0100000000002211, &F_0100000400002210, &F_0100000800000000] },
    Class { key: 0xc288f39a8a21d01d, name: "s-c288f39a8a21d01d", stages: &[&F_0100000400002210, &F_0100000800000000] },
    Class { key: 0xc32aa6a7d9e33cda, name: "s-c32aa6a7d9e33cda", stages: &[&F_0100000400402210, &F_0100608808000000, &F_01008000000024a1] },
    Class { key: 0xc357c8a7eaa9b506, name: "s-c357c8a7eaa9b506", stages: &[&F_0100001000000000] },
    Class { key: 0xc46d0b01ef690c77, name: "s-c46d0b01ef690c77", stages: &[&F_0100000800000000, &F_0100608408002210] },
    Class { key: 0xc5303b89c479061b, name: "s-c5303b89c479061b", stages: &[&F_0100000c00000000] },
    Class { key: 0xc7a04e215536e36e, name: "s-c7a04e215536e36e", stages: &[&F_0100000400402210, &F_010040000000000a, &F_0100618828000290, &F_01008000000024a1] },
    Class { key: 0xca11eff42c30ac42, name: "s-ca11eff42c30ac42", stages: &[&F_0100000800000000] },
    Class { key: 0xcac1b91bcb9f2049, name: "s-cac1b91bcb9f2049", stages: &[&F_0100000800000000] },
    Class { key: 0xcafb373161a2eed7, name: "s-cafb373161a2eed7", stages: &[&F_0100000400000000, &F_0100000400002210] },
    Class { key: 0xcb76db18d05f9a5d, name: "s-cb76db18d05f9a5d", stages: &[&F_0100000800000290, &F_0100000800402210, &F_0100400000000007, &F_0100400400000000, &F_01008000000064a1] },
    Class { key: 0xce10bd6a983b1d9f, name: "s-ce10bd6a983b1d9f", stages: &[&F_0100000000000001, &F_0100000400006410, &F_0100000800000000] },
    Class { key: 0xcedb19412f93411e, name: "s-cedb19412f93411e", stages: &[&F_0100000400000000, &F_010040000000221a] },
    Class { key: 0xcf293778f6259df3, name: "s-cf293778f6259df3", stages: &[&F_0100000000406611, &F_0100000c00000000] },
    Class { key: 0xcf3a30a85825b90f, name: "s-cf3a30a85825b90f", stages: &[&F_0100000400000000] },
    Class { key: 0xd0d1a88ce8120010, name: "s-d0d1a88ce8120010", stages: &[&F_0100000000002211, &F_0100000400000000, &F_0100608408000210] },
    Class { key: 0xd11880dfe5bc3e9a, name: "s-d11880dfe5bc3e9a", stages: &[&F_0100608428000000] },
    Class { key: 0xd20537bf87380aae, name: "s-d20537bf87380aae", stages: &[&F_0100000400006410, &F_0100000c00000000, &F_0100400000000007, &F_010040000000000a] },
    Class { key: 0xd68b5fd8aa369b2e, name: "s-d68b5fd8aa369b2e", stages: &[&F_0100000800000000, &F_0100400000002214] },
    Class { key: 0xd798691931177753, name: "s-d798691931177753", stages: &[&F_0100000400002210, &F_0100100800000000] },
    Class { key: 0xd85003b027fc0633, name: "s-d85003b027fc0633", stages: &[&F_010000000000e611, &F_0100000c00000000] },
    Class { key: 0xd8e06cae151ed479, name: "s-d8e06cae151ed479", stages: &[&F_0100000000002211, &F_0100000000002212, &F_0100000400000210] },
    Class { key: 0xd9ea06c1736bf4b0, name: "s-d9ea06c1736bf4b0", stages: &[&F_0100000400002210, &F_0100000800000000] },
    Class { key: 0xdf9196c209aa1d05, name: "s-df9196c209aa1d05", stages: &[&F_0100000800000290, &F_0100000800402210, &F_0100400000000007, &F_0100400400000000, &F_01008000000064a1] },
    Class { key: 0xe1fa1306b2337010, name: "s-e1fa1306b2337010", stages: &[&F_0100000400002210, &F_0100000800000000, &F_0100400000000007, &F_010040000000000a, &F_0100608408002290, &F_0100610818000000, &F_01008000000024a1, &F_0100e084080024b0] },
    Class { key: 0xe5060e68d8b23f0a, name: "s-e5060e68d8b23f0a", stages: &[&F_0100000400000000] },
    Class { key: 0xe59e1ebfa6f74613, name: "s-e59e1ebfa6f74613", stages: &[&F_0100000400000000, &F_0100000400002210] },
    Class { key: 0xe5d0f4470c2aa353, name: "s-e5d0f4470c2aa353", stages: &[&F_0100000000406411, &F_0100000400402210, &F_0100000400406410, &F_0100000800402210, &F_0100100800000000] },
    Class { key: 0xe6ee83c85f1b695a, name: "s-e6ee83c85f1b695a", stages: &[&F_0100000000002211, &F_0100000800000000, &F_0100400000000007, &F_010040000000000a, &F_010040000000641a] },
    Class { key: 0xe98a218dd1d631d8, name: "s-e98a218dd1d631d8", stages: &[&F_0100000400002290, &F_0100000800000080] },
    Class { key: 0xebb2416494bdc5a8, name: "s-ebb2416494bdc5a8", stages: &[&F_0100000400000000, &F_0100000c00000000, &F_0100400000000007, &F_010040000000000a] },
    Class { key: 0xecda530fa80b1f27, name: "s-ecda530fa80b1f27", stages: &[&F_0100000400002490, &F_0100000400402210, &F_010040000000000a, &F_0100608008000003, &F_0100608408000290, &F_0100610418002490, &F_01008000000024a1] },
    Class { key: 0xf0d9a16ca615a5de, name: "s-f0d9a16ca615a5de", stages: &[&F_0100000800000000, &F_0100608408002210] },
    Class { key: 0xf1377e58b5dc3455, name: "s-f1377e58b5dc3455", stages: &[&F_0100000c00000000, &F_0100608408006410] },
    Class { key: 0xf1e1b0e78129b4ce, name: "s-f1e1b0e78129b4ce", stages: &[&F_0100000000002211, &F_0100000000002411, &F_0100000400000000] },
    Class { key: 0xf3a40d0c612a8371, name: "s-f3a40d0c612a8371", stages: &[&F_0100610c18000080] },
    Class { key: 0xf48cd4f58d5d21ec, name: "s-f48cd4f58d5d21ec", stages: &[&F_0100000800000000, &F_0100400000006414] },
    Class { key: 0xf5202ed8fa63d61e, name: "s-f5202ed8fa63d61e", stages: &[&F_0100000000002211, &F_0100000400000000, &F_0100000400002290] },
    Class { key: 0xf9b6cba2382abbdd, name: "s-f9b6cba2382abbdd", stages: &[&F_0100000400000000, &F_010040000000221a] },
    Class { key: 0xfcd58b4913eb5418, name: "s-fcd58b4913eb5418", stages: &[&F_0100000400000000, &F_0100400000002214] },
    Class { key: 0xfe8f66c63124c4ff, name: "s-fe8f66c63124c4ff", stages: &[&F_0100000400000000, &F_0100001000002210, &F_010060841000e610] },
    Class { key: 0xff8bc98dcf0e848a, name: "s-ff8bc98dcf0e848a", stages: &[&F_0100000400002210, &F_0100000c00000000, &F_0100608408006410] },
];

const F_0100000000000001: StageClass = stage::<f_0100000000000001::M>(f_0100000000000001::run);
mod f_0100000000000001 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000000001;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000000002: StageClass = stage::<f_0100000000000002::M>(f_0100000000000002::run);
mod f_0100000000000002 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000000002;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000002211: StageClass = stage::<f_0100000000002211::M>(f_0100000000002211::run);
mod f_0100000000002211 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000002211;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000002212: StageClass = stage::<f_0100000000002212::M>(f_0100000000002212::run);
mod f_0100000000002212 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000002212;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000002411: StageClass = stage::<f_0100000000002411::M>(f_0100000000002411::run);
mod f_0100000000002411 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000002411;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000004411: StageClass = stage::<f_0100000000004411::M>(f_0100000000004411::run);
mod f_0100000000004411 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000004411;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000006491: StageClass = stage::<f_0100000000006491::M>(f_0100000000006491::run);
mod f_0100000000006491 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000006491;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010000000000e611: StageClass = stage::<f_010000000000e611::M>(f_010000000000e611::run);
mod f_010000000000e611 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010000000000e611;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010000000000e612: StageClass = stage::<f_010000000000e612::M>(f_010000000000e612::run);
mod f_010000000000e612 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010000000000e612;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010000000001e811: StageClass = stage::<f_010000000001e811::M>(f_010000000001e811::run);
mod f_010000000001e811 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010000000001e811;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010000000001e812: StageClass = stage::<f_010000000001e812::M>(f_010000000001e812::run);
mod f_010000000001e812 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010000000001e812;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000402212: StageClass = stage::<f_0100000000402212::M>(f_0100000000402212::run);
mod f_0100000000402212 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000402212;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010000000040221b: StageClass = stage::<f_010000000040221b::M>(f_010000000040221b::run);
mod f_010000000040221b {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010000000040221b;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000402411: StageClass = stage::<f_0100000000402411::M>(f_0100000000402411::run);
mod f_0100000000402411 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000402411;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000406411: StageClass = stage::<f_0100000000406411::M>(f_0100000000406411::run);
mod f_0100000000406411 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000406411;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000000406611: StageClass = stage::<f_0100000000406611::M>(f_0100000000406611::run);
mod f_0100000000406611 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000000406611;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400000000: StageClass = stage::<f_0100000400000000::M>(f_0100000400000000::run);
mod f_0100000400000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400000210: StageClass = stage::<f_0100000400000210::M>(f_0100000400000210::run);
mod f_0100000400000210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400000210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400000290: StageClass = stage::<f_0100000400000290::M>(f_0100000400000290::run);
mod f_0100000400000290 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400000290;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400002210: StageClass = stage::<f_0100000400002210::M>(f_0100000400002210::run);
mod f_0100000400002210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400002210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400002290: StageClass = stage::<f_0100000400002290::M>(f_0100000400002290::run);
mod f_0100000400002290 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400002290;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400002490: StageClass = stage::<f_0100000400002490::M>(f_0100000400002490::run);
mod f_0100000400002490 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400002490;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400006410: StageClass = stage::<f_0100000400006410::M>(f_0100000400006410::run);
mod f_0100000400006410 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400006410;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010000040000e810: StageClass = stage::<f_010000040000e810::M>(f_010000040000e810::run);
mod f_010000040000e810 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010000040000e810;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400402210: StageClass = stage::<f_0100000400402210::M>(f_0100000400402210::run);
mod f_0100000400402210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400402210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000400406410: StageClass = stage::<f_0100000400406410::M>(f_0100000400406410::run);
mod f_0100000400406410 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000400406410;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010000040040a610: StageClass = stage::<f_010000040040a610::M>(f_010000040040a610::run);
mod f_010000040040a610 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010000040040a610;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000800000000: StageClass = stage::<f_0100000800000000::M>(f_0100000800000000::run);
mod f_0100000800000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000800000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000800000080: StageClass = stage::<f_0100000800000080::M>(f_0100000800000080::run);
mod f_0100000800000080 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000800000080;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000800000210: StageClass = stage::<f_0100000800000210::M>(f_0100000800000210::run);
mod f_0100000800000210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000800000210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000800000290: StageClass = stage::<f_0100000800000290::M>(f_0100000800000290::run);
mod f_0100000800000290 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000800000290;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000800002210: StageClass = stage::<f_0100000800002210::M>(f_0100000800002210::run);
mod f_0100000800002210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000800002210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000800402210: StageClass = stage::<f_0100000800402210::M>(f_0100000800402210::run);
mod f_0100000800402210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000800402210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100000c00000000: StageClass = stage::<f_0100000c00000000::M>(f_0100000c00000000::run);
mod f_0100000c00000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100000c00000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100001000000000: StageClass = stage::<f_0100001000000000::M>(f_0100001000000000::run);
mod f_0100001000000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100001000000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100001000002210: StageClass = stage::<f_0100001000002210::M>(f_0100001000002210::run);
mod f_0100001000002210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100001000002210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100100400000000: StageClass = stage::<f_0100100400000000::M>(f_0100100400000000::run);
mod f_0100100400000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100100400000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100100800000000: StageClass = stage::<f_0100100800000000::M>(f_0100100800000000::run);
mod f_0100100800000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100100800000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100400000000004: StageClass = stage::<f_0100400000000004::M>(f_0100400000000004::run);
mod f_0100400000000004 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100400000000004;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100400000000006: StageClass = stage::<f_0100400000000006::M>(f_0100400000000006::run);
mod f_0100400000000006 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100400000000006;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100400000000007: StageClass = stage::<f_0100400000000007::M>(f_0100400000000007::run);
mod f_0100400000000007 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100400000000007;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010040000000000a: StageClass = stage::<f_010040000000000a::M>(f_010040000000000a::run);
mod f_010040000000000a {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010040000000000a;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100400000002214: StageClass = stage::<f_0100400000002214::M>(f_0100400000002214::run);
mod f_0100400000002214 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100400000002214;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010040000000221a: StageClass = stage::<f_010040000000221a::M>(f_010040000000221a::run);
mod f_010040000000221a {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010040000000221a;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100400000006414: StageClass = stage::<f_0100400000006414::M>(f_0100400000006414::run);
mod f_0100400000006414 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100400000006414;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010040000000641a: StageClass = stage::<f_010040000000641a::M>(f_010040000000641a::run);
mod f_010040000000641a {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010040000000641a;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100400000402214: StageClass = stage::<f_0100400000402214::M>(f_0100400000402214::run);
mod f_0100400000402214 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100400000402214;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100400400000000: StageClass = stage::<f_0100400400000000::M>(f_0100400400000000::run);
mod f_0100400400000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100400400000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100400800000000: StageClass = stage::<f_0100400800000000::M>(f_0100400800000000::run);
mod f_0100400800000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100400800000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100408400000003: StageClass = stage::<f_0100408400000003::M>(f_0100408400000003::run);
mod f_0100408400000003 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100408400000003;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608008000003: StageClass = stage::<f_0100608008000003::M>(f_0100608008000003::run);
mod f_0100608008000003 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608008000003;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608408000210: StageClass = stage::<f_0100608408000210::M>(f_0100608408000210::run);
mod f_0100608408000210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608408000210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608408000290: StageClass = stage::<f_0100608408000290::M>(f_0100608408000290::run);
mod f_0100608408000290 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608408000290;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608408002210: StageClass = stage::<f_0100608408002210::M>(f_0100608408002210::run);
mod f_0100608408002210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608408002210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608408002290: StageClass = stage::<f_0100608408002290::M>(f_0100608408002290::run);
mod f_0100608408002290 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608408002290;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608408002490: StageClass = stage::<f_0100608408002490::M>(f_0100608408002490::run);
mod f_0100608408002490 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608408002490;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608408006410: StageClass = stage::<f_0100608408006410::M>(f_0100608408006410::run);
mod f_0100608408006410 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608408006410;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608408402210: StageClass = stage::<f_0100608408402210::M>(f_0100608408402210::run);
mod f_0100608408402210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608408402210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_010060841000e610: StageClass = stage::<f_010060841000e610::M>(f_010060841000e610::run);
mod f_010060841000e610 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x010060841000e610;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608428000000: StageClass = stage::<f_0100608428000000::M>(f_0100608428000000::run);
mod f_0100608428000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608428000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608808000000: StageClass = stage::<f_0100608808000000::M>(f_0100608808000000::run);
mod f_0100608808000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608808000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100608808000210: StageClass = stage::<f_0100608808000210::M>(f_0100608808000210::run);
mod f_0100608808000210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100608808000210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100609008000000: StageClass = stage::<f_0100609008000000::M>(f_0100609008000000::run);
mod f_0100609008000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100609008000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100610018000003: StageClass = stage::<f_0100610018000003::M>(f_0100610018000003::run);
mod f_0100610018000003 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100610018000003;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100610418000290: StageClass = stage::<f_0100610418000290::M>(f_0100610418000290::run);
mod f_0100610418000290 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100610418000290;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100610418002210: StageClass = stage::<f_0100610418002210::M>(f_0100610418002210::run);
mod f_0100610418002210 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100610418002210;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100610418002490: StageClass = stage::<f_0100610418002490::M>(f_0100610418002490::run);
mod f_0100610418002490 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100610418002490;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100610818000000: StageClass = stage::<f_0100610818000000::M>(f_0100610818000000::run);
mod f_0100610818000000 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100610818000000;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100610818000290: StageClass = stage::<f_0100610818000290::M>(f_0100610818000290::run);
mod f_0100610818000290 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100610818000290;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100610c18000080: StageClass = stage::<f_0100610c18000080::M>(f_0100610c18000080::run);
mod f_0100610c18000080 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100610c18000080;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100618828000290: StageClass = stage::<f_0100618828000290::M>(f_0100618828000290::run);
mod f_0100618828000290 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100618828000290;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_01008000000022a1: StageClass = stage::<f_01008000000022a1::M>(f_01008000000022a1::run);
mod f_01008000000022a1 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x01008000000022a1;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_01008000000022ab: StageClass = stage::<f_01008000000022ab::M>(f_01008000000022ab::run);
mod f_01008000000022ab {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x01008000000022ab;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_01008000000024a1: StageClass = stage::<f_01008000000024a1::M>(f_01008000000024a1::run);
mod f_01008000000024a1 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x01008000000024a1;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_01008000000024b2: StageClass = stage::<f_01008000000024b2::M>(f_01008000000024b2::run);
mod f_01008000000024b2 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x01008000000024b2;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_01008000000064a1: StageClass = stage::<f_01008000000064a1::M>(f_01008000000064a1::run);
mod f_01008000000064a1 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x01008000000064a1;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_01008004000024a0: StageClass = stage::<f_01008004000024a0::M>(f_01008004000024a0::run);
mod f_01008004000024a0 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x01008004000024a0;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_01008004000064a0: StageClass = stage::<f_01008004000064a0::M>(f_01008004000064a0::run);
mod f_01008004000064a0 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x01008004000064a0;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_01008008000022a0: StageClass = stage::<f_01008008000022a0::M>(f_01008008000022a0::run);
mod f_01008008000022a0 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x01008008000022a0;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
const F_0100e084080024b0: StageClass = stage::<f_0100e084080024b0::M>(f_0100e084080024b0::run);
mod f_0100e084080024b0 {
    pub struct M;
    impl super::super::Form for M {
        const F: u64 = 0x0100e084080024b0;
    }
    pub(super) unsafe fn run(kind: u32, st: &super::St, j: &super::Job, b: &super::Bufs, t0: u32, t1: u32) -> bool {
        unsafe { <M as super::super::Parts>::run(kind, st, j, b, t0, t1) }
    }
}
